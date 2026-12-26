// Trunk avisa cuando el módulo de Rust está listo.
addEventListener("TrunkApplicationStarted", () => empezar(window.wasmBindings), { once: true });

const id = (nombre) => document.getElementById(nombre);
const lienzo = id("lienzo");
const pincel = lienzo.getContext("2d", { willReadFrequently: true });
let editor = null;

function empezar({ Editor }) {
  const usar = () => {
    const { width, height } = lienzo;
    editor?.free(); // la memoria de Rust no la recoge JavaScript
    editor = new Editor(width, height, new Uint8Array(pincel.getImageData(0, 0, width, height).data.buffer));
  };
  const pintar = () => pincel.putImageData(new ImageData(editor.pixeles(), editor.ancho, editor.alto), 0, 0);

  dibujarEjemplo();
  usar();
  id("estado").textContent = "Lista";

  id("archivo").addEventListener("change", async (e) => {
    const [archivo] = e.target.files;
    if (!archivo) return;
    try {
      const imagen = await createImageBitmap(archivo);
      const escala = Math.min(1, 2000 / Math.max(imagen.width, imagen.height));
      lienzo.width = Math.max(1, Math.round(imagen.width * escala));
      lienzo.height = Math.max(1, Math.round(imagen.height * escala));
      pincel.drawImage(imagen, 0, 0, lienzo.width, lienzo.height);
      usar();
      id("estado").textContent = `${lienzo.width} × ${lienzo.height}`;
    } catch {
      id("estado").textContent = "Ese archivo no parece una imagen";
    }
  });

  id("filtros").addEventListener("click", (e) => {
    const filtro = e.target.dataset.filtro;
    if (!filtro) return;
    const antes = performance.now();
    editor.aplicar(filtro, Number(id("fuerza").value));
    pintar();
    id("estado").textContent = `${filtro}: ${(performance.now() - antes).toFixed(1)} ms`;
  });
  id("deshacer").addEventListener("click", () => editor.deshacer() && pintar());
  id("rehacer").addEventListener("click", () => editor.rehacer() && pintar());
  id("guardar").addEventListener("click", () => {
    const enlace = document.createElement("a");
    enlace.download = "imagen.png";
    enlace.href = lienzo.toDataURL("image/png");
    enlace.click();
  });
}

function dibujarEjemplo() {
  const cielo = pincel.createLinearGradient(0, 0, 0, 300);
  cielo.addColorStop(0, "#2b6cb0");
  cielo.addColorStop(1, "#f6d365");
  pincel.fillStyle = cielo;
  pincel.fillRect(0, 0, 480, 300);
  pincel.fillStyle = "#fff3c4";
  pincel.beginPath();
  pincel.arc(360, 90, 34, 0, Math.PI * 2);
  pincel.fill();
  for (const [x, ancho, alto, color] of [[-40, 300, 150, "#2f5d50"], [150, 380, 190, "#1f3d36"]]) {
    pincel.fillStyle = color;
    pincel.beginPath();
    pincel.moveTo(x, 300);
    pincel.lineTo(x + ancho / 2, 300 - alto);
    pincel.lineTo(x + ancho, 300);
    pincel.fill();
  }
}
