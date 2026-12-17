import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { defineConfig, type Plugin } from 'vite';
import wasm from 'vite-plugin-wasm';
import topLevelAwait from 'vite-plugin-top-level-await';

const packageJson = JSON.parse(readFileSync(new URL('./package.json', import.meta.url), 'utf8'));

function gitCommit(): string {
    try {
        return execFileSync('git', ['rev-parse', '--short=7', 'HEAD'], { encoding: 'utf8' }).trim();
    } catch {
        return 'unknown';
    }
}

function appInfoPlugin(): Plugin {
    const version = packageJson.version;
    const commit = gitCommit();
    return {
        name: 'journey-app-info',
        transformIndexHtml(html) {
            return html
                .replaceAll('{{APP_VERSION}}', version)
                .replaceAll('{{APP_COMMIT}}', commit);
        },
    };
}

export default defineConfig({
    plugins: [
        appInfoPlugin(),
        wasm(),
        topLevelAwait()
    ],
    server: {
        fs: {
            allow: ['..'] //* Allow serving the WASM pkg from the root workspace
        }
    }
});