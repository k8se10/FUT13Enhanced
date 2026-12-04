# Security Policy

## Supported versions

FUT13Enhanced is pre-alpha and has no release. "Supported" means the `main` branch.

## What counts

This project runs a local server and loads a DLL into the game, so the issues
that matter most are:

- The server being reachable from anywhere other than your own PC
  (it is meant to listen on `127.0.0.1` only)
- Memory-safety bugs in the server or loader that crafted input could trigger
- The server reading or writing files outside its own data and log folders
- A way to trick someone into loading a DLL that isn't this project's
- The hosts script changing anything beyond its own marked block

## Reporting

Please don't post the details of a vulnerability in a public issue. Open an
issue that only asks for a private way to report it, and the maintainer
([@k8se10](https://github.com/k8se10)) will arrange one.
