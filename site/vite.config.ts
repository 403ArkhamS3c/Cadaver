import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

// Keep the CLI version shown in the terminal preview in sync with Cargo.toml.
const cargo = readFileSync(new URL("../Cargo.toml", import.meta.url), "utf8");
const version = cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1] ?? "0.1.0";

export default defineConfig({
  plugins: [react(), tailwindcss()],
  define: {
    __CADVER_VERSION__: JSON.stringify(version),
  },
  // Dev-only proxy so `npm run dev` talks to a local `cadaver serve`
  // (production is served by the Rust binary itself from site/dist).
  server: {
    proxy: {
      "/api": "http://127.0.0.1:7331",
    },
  },
  preview: {
    proxy: {
      "/api": "http://127.0.0.1:7331",
    },
  },
  build: {
    target: "es2020",
    assetsInlineLimit: 0,
    rollupOptions: {
      input: {
        main: resolve(__dirname, "index.html"),
        dashboard: resolve(__dirname, "dashboard.html"),
      },
    },
  },
});
