import { defineConfig, mergeConfig, type ConfigEnv, type UserConfig } from 'vite';
import baseConfig from './vite.config';

/**
 * Desktop-only HTML policy. The browser build keeps its original restrictive CSP.
 * Desktop artifacts are isolated in dist-desktop so web verification can never
 * accidentally inspect a desktop HTML bundle.
 */
function replaceExactlyOnce(source: string, search: string, replacement: string): string {
  const first = source.indexOf(search);
  if (first < 0 || source.indexOf(search, first + search.length) >= 0) {
    throw new Error(`Desktop HTML policy expected exactly one occurrence of: ${search}`);
  }
  return source.slice(0, first) + replacement + source.slice(first + search.length);
}

export default defineConfig(async (env: ConfigEnv) => {
  // Vite permits either an object config or a function/async function config.
  const resolvedBase = typeof baseConfig === 'function'
    ? await baseConfig(env)
    : baseConfig;
  const isDev = env.command === 'serve';
  const connectSources = isDev
    ? "connect-src 'self' ipc: http://ipc.localhost ws://127.0.0.1:5173"
    : "connect-src 'self' ipc: http://ipc.localhost";
  const desktopOverrides: UserConfig = {
    server: { host: '127.0.0.1', port: 5173, strictPort: true },
    build: { outDir: 'dist-desktop', emptyOutDir: true },
    plugins: [
      {
        name: 'fileforge-desktop-html-policy',
        transformIndexHtml: {
          order: 'post',
          handler(html: string) {
            let result = html;
            result = replaceExactlyOnce(result, "connect-src 'self'", connectSources);
            result = replaceExactlyOnce(
              result,
              'FileForge — локальные инструменты для файлов. Обработка выполняется в браузере.',
              'FileForge — локальная обработка файлов на этом устройстве.',
            );
            result = replaceExactlyOnce(
              result,
              'Файлы обрабатываются в браузере.',
              'Файлы обрабатываются локально на этом устройстве.',
            );
            result = replaceExactlyOnce(result, "media-src 'none'", "media-src 'self' blob:");
            result = replaceExactlyOnce(result, "worker-src 'self'", "worker-src 'self' blob:");
            if (!result.includes('ipc:')) {
              throw new Error('Desktop HTML CSP is missing the native IPC source.');
            }
            if (isDev && !result.includes('ws://127.0.0.1:5173')) {
              throw new Error('Desktop development CSP is missing the loopback-only Vite HMR source.');
            }
            if (!isDev && result.includes('ws://')) {
              throw new Error('Production desktop HTML CSP must not contain a WebSocket source.');
            }
            return result;
          },
        },
      },
    ],
  };
  return mergeConfig(resolvedBase, desktopOverrides);
});
