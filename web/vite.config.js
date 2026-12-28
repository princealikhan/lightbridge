import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// In `npm run dev` the page comes from Vite, so calls to LightBridge are passed through to it.
// changeOrigin makes them arrive addressed to 127.0.0.1:8765, which is all LightBridge accepts.
const lightbridge = { target: "http://127.0.0.1:8765", changeOrigin: true };
const calls = ["/setup", "/status", "/event", "/config", "/bulb", "/flash", "/sound", "/hooks", "/autostart"];

export default defineConfig({
  plugins: [react()],
  // fs.allow: the agents' marks live in ../assets/llms, outside this folder.
  server: { fs: { allow: [".."] }, proxy: Object.fromEntries(calls.map((path) => [path, lightbridge])) },
});
