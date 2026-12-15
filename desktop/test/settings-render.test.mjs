import test from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { fileURLToPath } from "node:url";

test("settings render with the system proxy summary and editable diagnosis URL", async () => {
  const result = await build({
    stdin: { contents: `
      import React from 'react';
      import { renderToStaticMarkup } from 'react-dom/server';
      import SettingsPage from './src/pages/settings-page.jsx';
      import DownloadConfigPage from './src/pages/download-config-page.jsx';
      import DownloadJobsPage from './src/pages/download-jobs-page.jsx';
      import StoragePage from './src/pages/storage-page.jsx';
      export const html = renderToStaticMarkup(React.createElement(SettingsPage, {
        status: {}, errors: {}, extension: {}, expandedSections: {output: true, proxy: true},
        galleryDlMessage: '', proxySettings: {proxy_mode: 'system'},
        outputSettings: {naming_mode: 'template', filename_template: '{username}_{tweet_id}', export_json: false, export_yaml: true},
        setOutputSettings: () => {}, saveOutputSettings: () => {},
        themePreference: 'dark', themeBusy: false, themeMessage: '', saveThemePreference: () => {},
        proxySystem: {backend: 'windows-os', static_proxies: [], bypass: [], child_coverage: 'inherits-environment'},
        proxyDiagnoseUrl: 'https://fixture.example/path', setProxyDiagnoseUrl: () => {},
      }));
      export const draftHtml = renderToStaticMarkup(React.createElement(SettingsPage, {
        status: {}, errors: {}, extension: {}, expandedSections: {proxy: true},
        proxySettings: {proxy_mode: 'manual', proxy_configured: true, proxy_active: true, proxy_summary: 'http://proxy.example:8080'},
        proxyMode: 'direct', proxyValue: '', proxyDiagnoseUrl: 'https://fixture.example/path',
      }));
      export const manualEmptyHtml = renderToStaticMarkup(React.createElement(SettingsPage, {
        status: {}, errors: {}, extension: {}, expandedSections: {proxy: true},
        proxySettings: {proxy_mode: 'system', proxy_configured: false, proxy_active: false},
        proxyMode: 'manual', proxyValue: '', proxyDiagnoseUrl: 'https://fixture.example/path',
      }));
      export const manualValidHtml = renderToStaticMarkup(React.createElement(SettingsPage, {
        status: {}, errors: {}, extension: {}, expandedSections: {proxy: true},
        proxySettings: {proxy_mode: 'system', proxy_configured: false, proxy_active: false},
        proxyMode: 'manual', proxyValue: 'http://127.0.0.1:41821', proxyDiagnoseUrl: 'https://fixture.example/path',
      }));
      export const configHtml = renderToStaticMarkup(React.createElement(DownloadConfigPage, {
        isWindows: true, errors: {}, expandedSections: {transfer: true},
        aria2: {found: false},
      }));
      export const jobsHtml = renderToStaticMarkup(React.createElement(DownloadJobsPage, {}));
      export const storageHtml = renderToStaticMarkup(React.createElement(StoragePage, {}));`, resolveDir: fileURLToPath(new URL('..', import.meta.url)), loader: 'jsx' },
    bundle: true, platform: 'node', format: 'cjs', jsx: 'automatic', write: false,
  });
  const mod = { exports: {} };
  new Function('module', 'exports', 'require', result.outputFiles[0].text)(mod, mod.exports, (await import('node:module')).createRequire(import.meta.url));
  assert.match(mod.exports.html, /https:\/\/fixture\.example\/path/);
  assert.match(mod.exports.draftHtml, /更改尚未保存/);
  assert.match(mod.exports.draftHtml, /正在使用/);
  assert.match(mod.exports.draftHtml, /value="direct" selected/);
  assert.doesNotMatch(mod.exports.draftHtml, /所有出站请求直连/);
  assert.doesNotMatch(mod.exports.html, /更改尚未保存/);
  assert.match(mod.exports.manualEmptyHtml, /手动模式需要填写代理地址/);
  assert.match(mod.exports.manualEmptyHtml, /<button[^>]*disabled[^>]*>保存代理设置/);
  assert.doesNotMatch(mod.exports.manualValidHtml, /手动模式需要填写代理地址/);
  assert.match(mod.exports.manualValidHtml, /更改尚未保存/);
  assert.match(mod.exports.manualValidHtml, /<button(?![^>]*disabled)[^>]*>保存代理设置/);
  assert.match(mod.exports.html, /Windows 系统代理/);
  assert.match(mod.exports.html, /id="theme-preference"/);
  assert.match(mod.exports.html, /role="radiogroup"/);
  assert.match(mod.exports.html, /系统/);
  assert.match(mod.exports.html, /浅色/);
  assert.match(mod.exports.html, /深色/);
  assert.match(mod.exports.html, /output-settings/);
  assert.match(mod.exports.html, /导出 tweet.json/);
  assert.match(mod.exports.html, /已有任务与批次保留原有命名及 JSON\/TXT 语义/);
  assert.match(mod.exports.html, /导出不删除数据库中的归档资料/);
  assert.match(mod.exports.html, /内部恢复清单只保存 Tweet 与媒体的身份、路径、大小和校验值，不复制正文、作者资料或回复\/引用关系/);
  assert.match(mod.exports.html, /任务绑定的业务元数据候选/);
  assert.match(mod.exports.html, /提交成功时在同一事务中清除该临时副本/);
  assert.match(mod.exports.html, /record-import-settings/);
  // The diagnosis field must sit inside a `.settings-fields` container: the
  // label and input styling is scoped to that class, so a bare `.settings-field`
  // renders as an unstyled native control.
  assert.match(mod.exports.html, /settings-fields proxy-diagnose-fields/);
  // Download mode and aria2 no longer live on the settings page.
  assert.doesNotMatch(mod.exports.html, /使用 aria2 传输媒体/);
  assert.match(mod.exports.configHtml, /aria2<\/code> 传输/);
  assert.match(mod.exports.configHtml, /下载配置/);
  // 拆分后的三个页面各自可渲染，且不互相携带对方的控件。
  assert.match(mod.exports.jobsHtml, /任务记录/);
  assert.doesNotMatch(mod.exports.jobsHtml, /使用 aria2 传输媒体/);
  assert.match(mod.exports.storageHtml, /存储位置/);
  assert.doesNotMatch(mod.exports.storageHtml, /aria2/);
});

test("download settings render the Windows aria2 manager or a non-Windows explanation", async () => {
  const result = await build({
    stdin: { contents: `
      import React from 'react';
      import { renderToStaticMarkup } from 'react-dom/server';
      import DownloadConfigPage from './src/pages/download-config-page.jsx';
      const props = {
        errors: {}, expandedSections: {transfer: true, aria2: true},
        aria2: {found: false},
        outputSettings: {naming_mode: 'template', filename_template: '{username}_{tweet_id}', export_json: false, export_yaml: true},
        setOutputSettings: () => {}, saveOutputSettings: () => {},
      };
      export const windowsHtml = renderToStaticMarkup(React.createElement(DownloadConfigPage, { ...props, isWindows: true }));
      export const linuxHtml = renderToStaticMarkup(React.createElement(DownloadConfigPage, { ...props, isWindows: false }));`, resolveDir: fileURLToPath(new URL('..', import.meta.url)), loader: 'jsx' },
    bundle: true, platform: 'node', format: 'cjs', jsx: 'automatic', write: false,
  });
  const mod = { exports: {} };
  new Function('module', 'exports', 'require', result.outputFiles[0].text)(mod, mod.exports, (await import('node:module')).createRequire(import.meta.url));
  assert.match(mod.exports.windowsHtml, /下载并安装/);
  assert.match(mod.exports.windowsHtml, /aria2<\/code> 传输/);
  assert.doesNotMatch(mod.exports.windowsHtml, /使用 aria2 传输媒体/);
  // aria2 install management is now conditionally rendered only on Windows;
  // a non-Windows build simply omits the Aria2Settings block instead of
  // printing an explicit "not available" notice.
  assert.doesNotMatch(mod.exports.linuxHtml, /下载并安装/);
  assert.doesNotMatch(mod.exports.linuxHtml, /aria2-settings/);
  assert.doesNotMatch(mod.exports.linuxHtml, /自定义 aria2 路径/);
  assert.match(mod.exports.windowsHtml, /aria2-settings/);
  assert.match(mod.exports.windowsHtml, /download-location-settings/);
});

test("Toggle handles Enter once and preserves native Space and busy behavior", async () => {
  const result = await build({
    stdin: { contents: `export { Toggle } from './src/components/ui/toggle.jsx';`, resolveDir: fileURLToPath(new URL('..', import.meta.url)), loader: 'jsx' },
    plugins: [{ name: 'toggle-hooks', setup(plugin) {
      plugin.onResolve({ filter: /^react$/ }, (args) => args.importer.endsWith('toggle.jsx') ? ({ path: 'react-hooks', namespace: 'toggle-test' }) : null);
      plugin.onLoad({ filter: /.*/, namespace: 'toggle-test' }, () => ({ contents: 'export const useRef = value => ({ current: value }); export const useEffect = () => {};', loader: 'js' }));
    } }],
    bundle: true, platform: 'node', format: 'cjs', jsx: 'automatic', write: false,
  });
  const mod = { exports: {} };
  new Function('module', 'exports', 'require', result.outputFiles[0].text)(mod, mod.exports, (await import('node:module')).createRequire(import.meta.url));
  const calls = [];
  const input = (props) => mod.exports.Toggle({ checked: false, onCheckedChange: (value) => calls.push(value), ...props }).props.children[0].props;
  let prevented = 0;
  const enter = { key: 'Enter', repeat: false, preventDefault: () => prevented++ };
  input({}).onKeyDown(enter);
  assert.deepEqual(calls, [true]);
  input({checked: true}).onKeyDown(enter);
  assert.deepEqual(calls, [true, false]);
  input({}).onKeyDown({...enter, repeat: true});
  input({disabled: true}).onKeyDown(enter);
  input({}).onKeyDown({...enter, key: ' '});
  assert.deepEqual(calls, [true, false]);
  assert.equal(prevented, 4);
  input({}).onChange({target: {checked: true}});
  assert.deepEqual(calls, [true, false, true]);
});

test("record import page renders inside cards with a mono root field", async () => {
  const result = await build({
    stdin: { contents: `
      import React from 'react';
      import { renderToStaticMarkup } from 'react-dom/server';
      import PreviewAcceptPage from './src/pages/preview-accept-page.jsx';
      export const html = renderToStaticMarkup(React.createElement(PreviewAcceptPage, {
        recordsJson: '{"schema_version":1,"kind":"tw2tg.download-records","records":[]}',
        archiveRoot: 'D:/Archive',
        previewResult: { entries: [{ identity: 'tweet-1', verdict: 'accept', reason: '' }] },
        previewMessage: '预览完成',
      }));
      export const failureHtml = renderToStaticMarkup(React.createElement(PreviewAcceptPage, { previewMessage: '预览失败：bad json' }));`,
      resolveDir: fileURLToPath(new URL('..', import.meta.url)), loader: 'jsx' },
    bundle: true, platform: 'node', format: 'cjs', jsx: 'automatic', write: false,
  });
  const mod = { exports: {} };
  new Function('module', 'exports', 'require', result.outputFiles[0].text)(mod, mod.exports, (await import('node:module')).createRequire(import.meta.url));
  // Both panels are cards now, and the root path field is monospace.
  assert.match(mod.exports.html, /class="ui-card"/);
  assert.match(mod.exports.html, /导出已归档记录/);
  assert.match(mod.exports.html, /导入记录/);
  assert.match(mod.exports.html, /id="record-import-root" class="mono-input"/);
  assert.match(mod.exports.html, /class="preview-table"/);
  // The action bars are one left-aligned row, not three spread-out buttons.
  assert.doesNotMatch(mod.exports.html, /batch-form-options/);
  // A failed preview must not render in the success color.
  assert.match(mod.exports.failureHtml, /settings-message settings-message-error/);
});
