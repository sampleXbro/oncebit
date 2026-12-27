#!/usr/bin/env node
// Starts the program that npm installed for this system.
'use strict';
const { spawn } = require('node:child_process');
const { programPath } = require('../lib/program.cjs');

function fail(message) {
  console.error(`oncebit: ${message}`);
  process.exitCode = 1;
}

function start(program) {
  const signals = ['SIGINT', 'SIGTERM', 'SIGHUP'];
  const pass = (signal) => child.kill(signal);
  // Before the start: a signal right behind it would end this script and leave the program alone.
  for (const signal of signals) process.on(signal, pass);
  const child = spawn(program, process.argv.slice(2), { stdio: 'inherit', windowsHide: true });
  child.on('error', (error) => fail(`cannot start ${program}: ${error.message}`));
  child.on('exit', (code, signal) => {
    for (const name of signals) process.off(name, pass);
    // End as the program did, so that the caller sees the same.
    if (signal) process.kill(process.pid, signal);
    else process.exitCode = code;
  });
}

try {
  start(programPath());
} catch (error) {
  fail(error.message);
}
