import { defineConfig, loadEnv } from 'vite';

// Set BROADWAY_HOST in a .env.local file, e.g.:
//   BROADWAY_HOST=http://192.168.1.42
// or run:   BROADWAY_HOST=http://broadway.local npm run dev
export default defineConfig(({ mode }) => {
  const env = loadEnv(mode, process.cwd(), '');
  const broadway = env.BROADWAY_HOST ?? 'http://distan.tv';

  return {
    root: 'src',
    base: './',
    build: {
      outDir: '../dist',
      emptyOutDir: true,
      target: 'es2020',
      cssCodeSplit: false,
      rollupOptions: {
        output: {
          entryFileNames: 'assets/[name].js',
          chunkFileNames: 'assets/[name].js',
          assetFileNames: 'assets/[name][extname]',
        },
      },
    },
    server: {
      port: 5173,
      proxy: {
        '/TVC': {
          target: broadway,
          changeOrigin: true,
          secure: false,
        },
      },
    },
  };
});