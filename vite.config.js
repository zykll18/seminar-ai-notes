import { copyFileSync, mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { defineConfig } from 'vite';

export default defineConfig({
  server: {
    strictPort: true,
  },
  plugins: [
    {
      name: 'copy-local-gsap',
      closeBundle() {
        const destination = resolve('dist/vendor');
        mkdirSync(destination, { recursive: true });
        copyFileSync(resolve('vendor/gsap.min.js'), resolve(destination, 'gsap.min.js'));
      },
    },
  ],
});
