/// <reference types="vite/client" />

declare module "*.vue" {
  import type { DefineComponent } from "vue";
  const component: DefineComponent<object, object, unknown>;
  export default component;
}

interface ImportMetaEnv {
  readonly VITE_APP_TITLE: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}

// Extend Window for Tauri runtime detection
declare global {
  interface Window {
    __TAURI_INTERNALS__?: Record<string, unknown>;
    clipboardData?: DataTransfer | null;
  }
}

export {};
