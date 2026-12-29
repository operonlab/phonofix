"""Pack checkpoint20 into fixed-order, little-endian f32 matrices for gru.rs."""
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
SHAPES = {"emb": None, "w_ih": (768, 256), "w_hh": (768, 256),
          "b_ih": (768,), "b_hh": (768,)}
arrays = {}
for cell, size in (("enc", 29), ("dec", 74)):
    for name, shape in SHAPES.items():
        arrays[f"{cell}_{name}"] = shape or (size, 256)
arrays.update(fc_w=(74, 256), fc_b=(74,))

data = bytearray(b"PFGRU001")
with np.load(ROOT.parents[1] / "reference/checkpoint20.npz", allow_pickle=False) as model:
    for name, shape in arrays.items():
        matrix = model[name]
        if matrix.shape != shape or matrix.dtype != np.float32 or not np.isfinite(matrix).all():
            raise ValueError(f"invalid tensor {name}")
        if "_w" in name:
            matrix = matrix.T
        data.extend(matrix.astype("<f4", copy=False).tobytes())
(ROOT / "data/gru.bin").write_bytes(data)
