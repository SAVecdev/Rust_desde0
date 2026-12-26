import * as rust from "./paquete/puente.js";

console.log(rust.saludar("Begoña"));
console.log("edad:", rust.leer_edad(" 42 "));
for (const malo of ["cien", "200"]) {
  try {
    rust.leer_edad(malo);
  } catch (e) {
    console.log("excepción:", e.message);
  }
}

const c = new rust.Contador();
console.log("media de nada:", c.media);
c.anotar(4);
c.anotar_todos(new Float64Array([6, 8]));
console.log("media:", c.media);
c.free();

const lista = [];
rust.primos(20, (n) => lista.push(n));
console.log("primos:", lista.join(" "));

const lenta = new Promise((listo) => setTimeout(() => listo("llegó tarde"), 50));
console.log(await rust.mayusculas(lenta));
await rust.mayusculas(Promise.reject("sin conexión")).catch((e) => console.log("rechazada:", e));

if (process.argv[2] === "medir") {
  const numeros = new Float64Array(1_000_000).fill(1.5);
  const cronometro = (nombre, f) => {
    f(); // la primera vuelta calienta los motores
    const antes = performance.now();
    f();
    console.log(`${nombre}: ${(performance.now() - antes).toFixed(1)} ms`);
  };
  cronometro("un millón de cruces ", () => {
    const x = new rust.Contador();
    for (const n of numeros) x.anotar(n);
    x.free();
  });
  cronometro("un cruce con un millón", () => {
    const x = new rust.Contador();
    x.anotar_todos(numeros);
    x.free();
  });
  const textos = Array.from({ length: 100_000 }, (_, i) => `persona ${i}`);
  cronometro("cien mil textos     ", () => textos.forEach((t) => rust.saludar(t)));
}
