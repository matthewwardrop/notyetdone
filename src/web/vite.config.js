import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

const apiTarget = process.env.TASKDB_SERVER_URL || 'http://127.0.0.1:4000';

export default defineConfig({
  plugins: [react()],
  server: {
    host: '0.0.0.0',
    port: 5173,
    proxy: {
      '/v1/graphql/ws': {
        target: apiTarget.replace(/^http/, 'ws'),
        ws: true,
      },
      '/v1/ws/sync': {
        target: apiTarget.replace(/^http/, 'ws'),
        ws: true,
      },
      '/v1': {
        target: apiTarget,
        changeOrigin: true,
        ws: true,
      },
      '/health': {
        target: apiTarget,
        changeOrigin: true,
      },
    },
  },
});
