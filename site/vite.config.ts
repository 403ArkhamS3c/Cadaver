import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import { readFileSync } from "node:fs";

// Keep the CLI version shown in the terminal preview in sync with Cargo.toml.
const cargo = readFileSync(new URL("../Cargo.toml", import.meta.url), "utf8");
const version = cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1] ?? "0.1.0";

export default defineConfig({
  plugins: [react(), tailwindcss()],
  define: {
    __CADVER_VERSION__: JSON.stringify(version),
  },
  build: {
    target: "es2020",
    assetsInlineLimit: 0,
  },
});
