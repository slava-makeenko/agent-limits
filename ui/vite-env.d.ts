// The Vite config is type-checked with the UI, without @types/node.
declare namespace NodeJS {
  interface ProcessEnv {
    TAURI_DEV_HOST?: string;
    TAURI_ENV_PLATFORM?: string;
    TAURI_ENV_DEBUG?: string;
  }
  interface Process {
    env: ProcessEnv;
  }
}
declare var process: NodeJS.Process;
