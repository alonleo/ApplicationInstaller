import { createApp, type ComponentPublicInstance } from "vue";
import { createPinia } from "pinia";
import "./styles/tokens.css";
import "./styles/global.css";
import ElementPlus from "element-plus";
import "element-plus/dist/index.css";
import "element-plus/theme-chalk/dark/css-vars.css";
import "./styles/element-overrides.css";
import * as ElementPlusIconsVue from "@element-plus/icons-vue";
import App from "./App.vue";
import router from "./router";
import { useThemeStore } from "./stores/theme";

const app = createApp(App);

// Register all Element Plus icons globally
for (const [key, component] of Object.entries(ElementPlusIconsVue)) {
  app.component(key, component);
}

app.use(ElementPlus);
const pinia = createPinia();
app.use(pinia);
app.use(router);

// Register global $t for template translations
const themeStore = useThemeStore(pinia);
app.config.globalProperties.$t = (
  key: string,
  params?: Record<string, unknown>,
) => themeStore.t(key, params);

// Global error handler for better diagnostics
app.config.errorHandler = (
  err: unknown,
  instance: ComponentPublicInstance | null,
  info: string,
) => {
  console.error("[Global Error]", err, info);
};

// Apply saved theme before mounting (prevents flash of wrong theme)
(async () => {
  try {
    await themeStore.initTheme();
  } catch (e) {
    console.error("Failed to initialize theme:", e);
  }
  app.mount("#app");
})();
