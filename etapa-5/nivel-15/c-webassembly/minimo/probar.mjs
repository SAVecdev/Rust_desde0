import { readFile } from "node:fs/promises";

const ruta = "target/wasm32-unknown-unknown/release/minimo.wasm";
const bytes = await readFile(process.argv[2] ?? ruta);
console.log("primeros bytes:", [...bytes.slice(0, 8)].join(" "));
console.log("tamaño:", bytes.length < 100_000 ? "menos de 100 KB" : "más de 100 KB");

const modulo = await WebAssembly.compile(bytes);
console.log("ofrece:", WebAssembly.Module.exports(modulo).map((e) => `${e.name} (${e.kind})`).join(", "));
console.log("pide:", WebAssembly.Module.imports(modulo).length, "cosas");

const { exports: rust } = await WebAssembly.instantiate(modulo);
console.log("sumar(2, 3) =", rust.sumar(2, 3));
console.log("sumar(2147483647, 1) =", rust.sumar(2147483647, 1));

// Un texto no cabe en un número: hay que escribirlo en la memoria del módulo.
const texto = new TextEncoder().encode("Murciélago");
const inicio = rust.reservar(texto.length);
new Uint8Array(rust.memory.buffer, inicio, texto.length).set(texto);
console.log("vocales =", rust.vocales(inicio, texto.length));
rust.liberar(inicio, texto.length);

try {
  rust.dividir(1, 0);
} catch (e) {
  console.log("dividir(1, 0) →", e.constructor.name + ":", e.message);
}
console.log("páginas de memoria:", rust.memory.buffer.byteLength / 65536);
