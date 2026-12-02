// Arma el instalador de Nova (v0.9): `npm.cmd run instalador`.
//
// 1. Copia el modelo de "Oye Nova" de tu carpeta de modelos de voz a
//    src-tauri/recursos-locales/ (ignorada por git: el modelo nunca va al repo).
// 2. Corre `tauri build` con tauri.instalador.conf.json, que suma ese archivo
//    como recurso. Así `tauri dev` no lo necesita.
// 3. Dice dónde quedó el .exe.
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";

const raiz = join(import.meta.dirname, "..");
const local = process.env.LOCALAPPDATA;
if (!local) {
  console.error("No encuentro %LOCALAPPDATA%: esto es solo para Windows.");
  process.exit(1);
}

const modelo = join(local, "com.augustraver.nova", "voz", "modelos", "oye_nova.onnx");
if (!existsSync(modelo)) {
  console.error(`No encuentro el modelo de «Oye Nova» en ${modelo}.`);
  console.error("Sin él, una instalación nueva no tendría la palabra clave. Copialo ahí y probá de nuevo.");
  process.exit(1);
}
const recursos = join(raiz, "src-tauri", "recursos-locales");
mkdirSync(recursos, { recursive: true });
copyFileSync(modelo, join(recursos, "oye_nova.onnx"));
console.log(`Modelo de «Oye Nova» listo (${(statSync(modelo).size / 1e6).toFixed(1)} MB).`);

// Un solo texto (sin argumentos sueltos): con `shell` Node no los escapa.
const build = spawnSync("npm.cmd run tauri build -- --config src-tauri/tauri.instalador.conf.json", {
  cwd: raiz,
  stdio: "inherit",
  shell: true,
});
if (build.status !== 0) process.exit(build.status ?? 1);

const carpeta = join(raiz, "src-tauri", "target", "release", "bundle", "nsis");
const exe = readdirSync(carpeta).filter((f) => f.endsWith("-setup.exe"));
console.log(`\nInstalador listo: ${join(carpeta, exe.at(-1) ?? "")}`);
