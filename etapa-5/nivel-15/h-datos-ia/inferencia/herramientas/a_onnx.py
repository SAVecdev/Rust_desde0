"""Pasa los pesos de safetensors a ONNX. Necesita: pip install numpy onnx

Leer safetensors no necesita biblioteca: 8 bytes con el tamaño, un JSON que
dice dónde está cada tensor, y los números uno detrás de otro.
"""
import json
import pathlib
import struct

import numpy as np
import onnx
from onnx import TensorProto, helper, numpy_helper

aqui = pathlib.Path(__file__).parent.parent / "modelo"
b = (aqui / "cifras.safetensors").read_bytes()
fin = 8 + struct.unpack("<Q", b[:8])[0]
pesos = {}
for nombre, d in json.loads(b[8:fin]).items():
    if nombre != "__metadata__":
        desde, hasta = d["data_offsets"]
        pesos[nombre] = np.frombuffer(b[fin + desde : fin + hasta], "<f4").reshape(d["shape"])

grafo = helper.make_graph(
    [
        helper.make_node("Gemm", ["x", "primera.weight", "primera.bias"], ["a"], transB=1),
        helper.make_node("Relu", ["a"], ["b"]),
        helper.make_node("Gemm", ["b", "segunda.weight", "segunda.bias"], ["notas"], transB=1),
    ],
    "cifras",
    [helper.make_tensor_value_info("x", TensorProto.FLOAT, ["N", 144])],
    [helper.make_tensor_value_info("notas", TensorProto.FLOAT, ["N", 10])],
    [numpy_helper.from_array(v.copy(), k) for k, v in sorted(pesos.items())],
)
modelo = helper.make_model(grafo, opset_imports=[helper.make_opsetid("", 17)], ir_version=8)
onnx.checker.check_model(modelo)
onnx.save(modelo, aqui / "cifras.onnx")
print("escrito", (aqui / "cifras.onnx").stat().st_size, "bytes")
