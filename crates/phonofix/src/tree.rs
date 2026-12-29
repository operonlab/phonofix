use super::*;
use std::{sync::Mutex, thread};

fn parallel<T: Send, U: Send>(
    inputs: Vec<T>,
    jobs: usize,
    run: impl Fn(T) -> Result<U> + Sync,
) -> Result<Vec<U>> {
    let workers = jobs.min(inputs.len());
    if workers <= 1 {
        return inputs.into_iter().map(run).collect();
    }
    let queue = Mutex::new(inputs.into_iter().enumerate());
    let work = || {
        let mut results = Vec::new();
        loop {
            let next = queue.lock().unwrap().next();
            let Some((index, input)) = next else { break };
            results.push((index, run(input)));
        }
        results
    };
    thread::scope(|scope| {
        let handles: Vec<_> = (1..workers).map(|_| scope.spawn(work)).collect();
        let mut results = work();
        for handle in handles {
            results.extend(
                handle
                    .join()
                    .unwrap_or_else(|p| std::panic::resume_unwind(p)),
            );
        }
        // Completion order must not decide which error or tied candidate wins.
        results.sort_unstable_by_key(|r| r.0);
        results.into_iter().map(|(_, result)| result).collect()
    })
}

pub(super) fn prepare(
    groups: Vec<(Lang, Dictionary)>,
    protect: &[String],
    jobs: usize,
) -> Result<Vec<Corrector>> {
    parallel(groups, jobs, |(lang, dict)| {
        Corrector::from_dict(lang, dict, protect)
    })
}

impl Corrector {
    pub(super) fn needs_tokens(&self, text: &str, exact: bool) -> bool {
        (!exact
            && ((self.lang == Lang::Zh && self.options.word_guard)
                || (self.lang == Lang::En
                    && self.options.cross_script
                    && text.contains(pinyin::han))))
            || (self.fold_map.is_some()
                && self
                    .native()
                    .iter()
                    .any(|(_, c)| c.convert.iter().any(|s| s.contains(pinyin::han))))
    }

    fn splittable(&self, text: &str, exact: bool) -> bool {
        // Jieba's reverse DP includes the suffix in floating-point tie breaks.
        // Expanding lowercase mappings switch the whole conversion pass to ASCII.
        !self.needs_tokens(text, exact)
            && !((self.fold_map.is_some() || !self.exact_converts.is_empty()) && text.contains('İ'))
            && !self.protected.iter().any(|s| s.contains(['\r', '\n']))
            && !self.dict.0.iter().any(|(term, c)| {
                term.contains(['\r', '\n'])
                    || c.aliases
                        .iter()
                        .chain(&c.convert)
                        .any(|s| s.contains(['\r', '\n']))
            })
    }

    // Literal aliases and protection can use a different script from the headword.
    fn can_skip(&self, text: &str, exact: bool) -> bool {
        if self.fold_map.is_some()
            || !self.exact_converts.is_empty()
            || self.needs_tokens(text, exact)
        {
            return false;
        }
        let possible = match self.lang {
            Lang::Zh => {
                text.contains(|c: char| c.is_ascii_alphanumeric() || ('一'..='鿿').contains(&c))
            }
            Lang::En => {
                text.bytes().any(|b| b.is_ascii_alphanumeric())
                    || (self.options.cross_script && text.contains(cross::katakana))
            }
            Lang::Ja => !text.trim().is_empty(),
            Lang::Ko => text.contains(|c: char| !c.is_ascii() || c.is_ascii_uppercase()),
        };
        !possible
            && self
                .protected
                .iter()
                .chain(self.items.iter().map(|i| &i.alias))
                .all(|s| match self.lang {
                    Lang::Zh => s.contains(|c: char| {
                        c.is_ascii_alphanumeric() || ('一'..='鿿').contains(&c)
                    }),
                    Lang::En => s.bytes().any(|b| b.is_ascii_alphanumeric()),
                    Lang::Ja => !s.trim().is_empty(),
                    Lang::Ko => s.contains(ko::is_hangul),
                })
    }
}

fn chunks(text: &str, jobs: usize) -> Vec<(usize, &str)> {
    let target = text.len().div_ceil(jobs.saturating_mul(4));
    let mut parts = Vec::new();
    let mut start = 0;
    let mut offset = 0;
    for (i, _) in text.match_indices('\n') {
        if i + 1 - start >= target {
            let part = &text[start..=i];
            parts.push((offset, part));
            offset += part.chars().count();
            start = i + 1;
        }
    }
    if start < text.len() || parts.is_empty() {
        parts.push((offset, &text[start..]));
    }
    parts
}

pub(super) fn sequence(
    engines: &[Corrector],
    text: &str,
    exact: bool,
    jobs: usize,
) -> Result<Correction> {
    let Some(first) = engines.first() else {
        return Ok(Correction {
            text: text.into(),
            changes: vec![],
        });
    };
    let jobs = if text.len() < 4096 { 1 } else { jobs.max(1) };
    let ctx = boundaries(text);
    let contexts = parallel(engines.iter().collect(), jobs, |engine| {
        Ok(Context::new(engine, text, &ctx))
    })?;
    let parts = if jobs > 1 && text.contains('\n') {
        chunks(text, jobs)
    } else {
        vec![(0, text)]
    };
    let mut cells = Vec::new();
    for (engine, context) in engines.iter().zip(&contexts) {
        if parts.len() > 1 && engine.splittable(text, exact) {
            for &(offset, part) in &parts {
                cells.push((engine, context, offset, part));
            }
        } else {
            cells.push((engine, context, 0, text));
        }
    }
    let scans = parallel(cells, jobs, |(engine, context, offset, part)| {
        if engine.can_skip(part, exact) {
            Ok(None)
        } else {
            engine.scan(part, context, offset, exact).map(Some)
        }
    })?;
    let mut combined = Scan::new_raw(first, text, &contexts[0], 0);
    for mut scan in scans.into_iter().flatten() {
        let offset = scan.offset;
        for (x, y) in combined.busy[offset..].iter_mut().zip(scan.busy) {
            *x |= y;
        }
        for c in scan.changes.iter_mut().chain(&mut scan.conversions) {
            c.start += offset;
            c.end += offset;
        }
        combined.changes.extend(scan.changes);
        combined.conversions.extend(scan.conversions);
    }
    Ok(combined.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordered_errors_and_panics() {
        let result = parallel(vec![3, 2, 1], 3, |n| -> Result<()> { Err(n.to_string()) });
        assert_eq!(result.unwrap_err(), "3");
        let panic = std::panic::catch_unwind(|| {
            parallel(vec![1, 2], 2, |n| {
                assert_ne!(n, 2);
                Ok(n)
            })
        });
        assert!(panic.is_err());
    }

    #[test]
    fn selector_preserves_literal_and_protected_spans() -> Result<()> {
        for (lang, alias) in [(Lang::En, "カナ"), (Lang::Zh, "🙂"), (Lang::Ko, "abc")] {
            let mut c = Corrector::new(lang, serde_json::json!({"Target":[alias]}))?;
            if lang == Lang::En {
                c.items.iter_mut().find(|i| i.explicit).unwrap().sound = Sound::KanaLiteral;
            }
            if lang == Lang::Zh {
                c.native_terms = Some(1);
            }
            let expected = c.correct_with_changes(alias, true)?;
            assert_eq!(expected.text, "Target");
            assert_eq!(
                Corrector::correct_all(&[c], alias, true)?.text,
                expected.text
            );
        }
        Ok(())
    }
}
