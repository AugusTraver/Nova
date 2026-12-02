// Arma un paquete de Nova para instalar en otra compu (v0.9):
// `npm.cmd run paquete`. Deja `Nova-<versión>.zip` en tu carpeta Descargas.
//
// Lleva la app tal cual, SIN tus datos ni tus keys:
// - el instalador (de `npm.cmd run instalador`);
// - los programas y modelos de voz (Whisper con y sin placa NVIDIA, Piper,
//   la voz y "Oye Nova"), así la otra compu no baja 1,4 GB;
// - `Instalar.cmd`, que instala Nova, copia la voz y la abre;
// - `LÉAME.txt` con lo que falta cargar (las keys, que son de cada uno).
//
// No lleva: la base (%APPDATA%\com.augustraver.nova), el llavero, el
// registro de errores ni las copias para deshacer.
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";

const raiz = join(import.meta.dirname, "..");
const { version } = JSON.parse(readFileSync(join(raiz, "package.json"), "utf8"));
const local = process.env.LOCALAPPDATA;
if (!local) {
  console.error("No encuentro %LOCALAPPDATA%: esto es solo para Windows.");
  process.exit(1);
}
const descargas = join(homedir(), "Downloads");
const nombreInstalador = `Nova_${version}_x64-setup.exe`;

// El instalador: el recién armado o el que quedó en Descargas.
const instalador = [join(raiz, "src-tauri", "target", "release", "bundle", "nsis", nombreInstalador), join(descargas, nombreInstalador)].find(existsSync);
if (!instalador) {
  console.error(`No encuentro ${nombreInstalador}. Armalo primero con: npm.cmd run instalador`);
  process.exit(1);
}

const voz = join(local, "com.augustraver.nova", "voz");
// Solo lo que hace falta: nada de los .pid ni de los audios temporales.
const deVoz = ["modelos", "piper", "whisper-cpu", "whisper-cuda"].filter((c) => existsSync(join(voz, c)));
if (!deVoz.includes("modelos")) {
  console.error(`No encuentro los modelos de voz en ${voz}. Bajalos desde Ajustes > Voz.`);
  process.exit(1);
}

const armado = join(tmpdir(), `nova-paquete-${version}`);
rmSync(armado, { recursive: true, force: true });
mkdirSync(join(armado, "voz"), { recursive: true });
cpSync(instalador, join(armado, nombreInstalador));
for (const carpeta of deVoz) {
  console.log(`Copiando voz\\${carpeta}…`);
  cpSync(join(voz, carpeta), join(armado, "voz", carpeta), { recursive: true });
}

// Instalar.cmd: CRLF y en UTF-8 (chcp 65001), así se ven los acentos.
const instalar = [
  "@echo off",
  "chcp 65001 >nul",
  "echo Instalando Nova " + version + "...",
  `"%~dp0${nombreInstalador}" /S`,
  "if errorlevel 1 (",
  "  echo No se pudo instalar Nova.",
  "  pause",
  "  exit /b 1",
  ")",
  "echo Copiando la voz (puede tardar un minuto)...",
  'robocopy "%~dp0voz" "%LOCALAPPDATA%\\com.augustraver.nova\\voz" /E /XC /XN /XO /NFL /NDL /NJH /NJS /NP >nul',
  'start "" "%LOCALAPPDATA%\\Nova\\nova.exe"',
  "echo.",
  "echo Listo. Nova quedo en la bandeja, al lado del reloj: abrila con Ctrl+Shift+Espacio.",
  "echo Para que el asistente conteste, carga una key de Groq en Ajustes - Asistente (ver LÉAME.txt).",
  "pause",
  "",
].join("\r\n");
writeFileSync(join(armado, "Instalar.cmd"), instalar, "utf8");

const leame = `Nova ${version}
==========

Cómo instalarla
1. Antes de descomprimir: clic derecho en el .zip > Propiedades > tildá "Desbloquear" > Aceptar.
   Así Windows no frena el instalador por venir de internet.
2. Descomprimí el .zip y hacé doble clic en Instalar.cmd.
   Instala Nova para tu usuario (sin permisos de administrador), copia la voz y la abre.
   Si Windows dice "Windows protegió tu PC": "Más información" > "Ejecutar de todas formas".
3. Nova queda en la bandeja, al lado del reloj, y arranca sola con Windows.
   Se abre con Ctrl+Shift+Espacio o diciendo "Oye Nova".

Lo que hay que cargar (son de cada uno, no vienen en el paquete)
- Ajustes > Asistente: una key de Groq (gratis en console.groq.com). Sin key, el asistente no contesta;
  el resto del panel anda igual.
- Opcionales: Gemini (respaldo), Tavily (buscar en internet), YouTube, una voz de Azure, ElevenLabs u OpenAI,
  Google Calendar y Gmail, Spotify. Todo desde Ajustes.

Requisitos
- Windows 10 u 11 de 64 bits. Si falta WebView2, el instalador lo baja (pide internet una vez).
- Con placa NVIDIA, Whisper usa la placa; si no, usa el procesador (más lento).

Para desinstalar: Configuración > Aplicaciones > Nova.
`;
writeFileSync(join(armado, "LÉAME.txt"), "﻿" + leame.replace(/\n/g, "\r\n"), "utf8");

// El zip con el tar de Windows; sin comprimir (los modelos no se achican y
// así tarda mucho menos).
const zip = join(descargas, `Nova-${version}.zip`);
rmSync(zip, { force: true });
console.log("Armando el .zip…");
const tar = spawnSync("tar.exe", ["-a", "-c", "-f", zip, "--options", "zip:compression=store", "-C", armado, "."], { stdio: "inherit" });
rmSync(armado, { recursive: true, force: true });
if (tar.status !== 0) {
  console.error("No pude armar el .zip.");
  process.exit(tar.status ?? 1);
}
console.log(`\nPaquete listo: ${zip} (${(statSync(zip).size / 1e9).toFixed(2)} GB)`);
console.log("Lleva el instalador, la voz, Instalar.cmd y LÉAME.txt. Ni tus datos ni tus keys.");
