import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vite';

// miuix 图标集没有的硬件与场景图标取自 Material Symbols，构建时只打包用到的部分。
// 方案的 icon 字段保存的就是这里的名称，删减前需确认没有内置方案在使用。
const GLYPHS = `tune verified ac_unit eco balance speed sports_esports bolt local_fire_department rocket_launch
nightlight star favorite science memory developer_board deployed_code neurology battery_charging_full contactless
light_mode cell_tower warning more_horiz sensors battery_alert mobile_off device_thermostat shield apps
automation power_settings_new restart_alt schedule lock code play_arrow upload download undo dashboard history
settings close content_copy edit delete help`.split(/\s+/);

function glyphs() {
  const id = 'virtual:glyphs';
  const dir = resolve(import.meta.dirname, 'node_modules/@material-symbols/svg-400/rounded');
  return {
    name: 'glyphs',
    resolveId: (s) => (s === id ? `\0${id}` : null),
    load(s) {
      if (s !== `\0${id}`) return null;
      const out = {};
      for (const name of GLYPHS) {
        const file = [`${dir}/${name}-fill.svg`, `${dir}/${name}.svg`].find(existsSync);
        if (!file) this.error(`图标不存在：${name}`);
        out[name] = readFileSync(file, 'utf8').match(/ d="([^"]+)"/)[1];
      }
      return `export default ${JSON.stringify(out)};`;
    },
  };
}

export default defineConfig({
  base: './',
  plugins: [vue(), glyphs()],
  build: {
    outDir: '../module/webroot',
    emptyOutDir: true,
    target: 'chrome111',
    chunkSizeWarningLimit: 800,
    modulePreload: false,
    rolldownOptions: {
      output: {
        entryFileNames: '[name].js',
        chunkFileNames: '[name].js',
        assetFileNames: '[name][extname]',
      },
    },
  },
});
