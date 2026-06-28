import { defineConfig } from "vitest/config";
import vue from "@vitejs/plugin-vue";

export default defineConfig({
  plugins: [vue()],
  test: {
    environment: "jsdom",
    globals: true,
    setupFiles: ["./tests/setup.js"],
    include: ["tests/**/*.{test,spec}.{js,ts}"],
    coverage: {
      provider: "v8",
      reporter: ["text"],
      include: ["src/**/*.{js,vue}"],
      exclude: ["src/main.js", "src/router/index.js"],
    },
  },
  resolve: {
    alias: {
      "@": "./src",
    },
  },
});
