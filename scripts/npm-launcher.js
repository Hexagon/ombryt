#!/usr/bin/env node
// Runs the ombryt binary that npm installed for this system. Packaged by scripts/registries.py.
"use strict";
const { spawn } = require("node:child_process");

const platform = `${process.platform}-${process.arch}`;
const exe = process.platform === "win32" ? "ombryt.exe" : "ombryt";

let binary;
try {
  binary = require.resolve(`@ombryt/${platform}/${exe}`);
} catch {
  console.error(
    `ombryt: @ombryt/${platform} is not installed. Either there is no build for this system, or optional ` +
      "dependencies were left out of the install (--omit=optional).\n" +
      "Other ways to install: https://ombryt.56k.guru/guide/getting-started/",
  );
  process.exit(1);
}

const child = spawn(binary, process.argv.slice(2), { stdio: "inherit" });

// `ombryt serve` runs until it is stopped: pass the signal on, and leave after it.
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) {
  process.on(signal, () => child.kill(signal));
}
child.on("error", (error) => {
  console.error(`ombryt: ${error.message}`);
  process.exit(1);
});
child.on("exit", (code, signal) => {
  if (signal) {
    process.removeAllListeners(signal);
    process.kill(process.pid, signal);
  } else {
    process.exit(code);
  }
});
