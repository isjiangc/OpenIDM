import { reactive } from 'vue';

export const LOCALES = ['en', 'zh-CN', 'zh-TW'];
export const LOCALE_MODES = ['en', 'zh-CN', 'zh-TW', 'auto'];
const LOCALE_KEY = 'openidm-locale';

// 界面语言：默认英文；auto 模式跟随系统语言（无法识别时回退英文）。
export const locale = reactive({ mode: 'en', lang: 'en' });

export const LOCALE_NAMES = {
  en: 'English',
  'zh-CN': '简体中文',
  'zh-TW': '繁體中文',
  auto: 'auto',
};

const en = {
  'window.title': 'OpenIDM - Download Manager',
  'app.sub': 'Internet Download Manager',
  'notice.ready': 'Ready',
  'notice.error': 'Error: {msg}',
  'notice.done': 'Operation completed',
  'notice.added': 'Download task added',
  'notice.deleted': 'Task deleted',
  'notice.deletedFile': 'Task and local file deleted',
  'notice.single': 'This version supports single selection; click a task row to select it',
  'titlebar.defaultDir': 'Default folder: {dir}',
  'theme.light': 'Light',
  'theme.dark': 'Dark',
  'theme.toLight': 'Switch to light mode (Ctrl+D)',
  'theme.toDark': 'Switch to dark mode (Ctrl+D)',
  'theme.buttonLight': '☀ Light',
  'theme.buttonDark': '☾ Dark',
  'lang.label': 'Language',
  'lang.auto': 'Auto (System)',
  'lang.title': 'Switch interface language',
  'menu.file': 'File(F)', 'menu.edit': 'Edit(E)', 'menu.task': 'Tasks(T)',
  'menu.view': 'View(V)', 'menu.tools': 'Tools(O)', 'menu.help': 'Help(H)',
  'menu.new': 'New Download...', 'menu.clearCompleted': 'Clear Completed Tasks',
  'menu.hideWindow': 'Hide to System Tray', 'menu.quit': 'Quit OpenIDM', 'menu.about': 'About OpenIDM',
  'menu.selectAll': 'Select All', 'menu.focusSearch': 'Search Filename',
  'menu.startSelected': 'Start Selected', 'menu.pauseSelected': 'Pause Selected',
  'menu.deleteSelected': 'Delete Selected', 'menu.retrySelected': 'Retry Selected',
  'menu.startAll': 'Start All', 'menu.pauseAll': 'Pause All',
  'menu.themeLight': 'Light Mode', 'menu.themeDark': 'Dark Mode', 'menu.themeSystem': 'Follow System',
  'menu.toggleTheme': 'Toggle Theme', 'menu.language': 'Language',
  'menu.openDir': 'Open Download Folder', 'menu.openSelectedDir': 'Open Selected Task Folder',
  'menu.openFile': 'Open Completed File',
  'tool.new': '＋ New Download', 'tool.start': '▶ Start', 'tool.pause': '⏸ Pause',
  'tool.delete': '✕ Delete', 'tool.startAll': '▶▶ Start All', 'tool.pauseAll': '⏸⏸ Pause All',
  'tool.clearCompleted': '⌫ Clear Completed', 'tool.openDir': '📁 Open Folder',
  'side.title': 'Categories', 'side.all': 'All Tasks', 'side.active': 'Downloading',
  'side.completed': 'Completed', 'side.failed': 'Failed', 'side.multithread': 'Multi-connection segmented download',
  'search.label': 'Search', 'search.placeholder': 'Filter by filename or URL', 'search.count': '{n} tasks',
  'col.name': 'File Name', 'col.size': 'Size', 'col.progress': 'Progress',
  'col.speed': 'Speed', 'col.eta': 'Time Left', 'col.status': 'Status',
  'table.empty': 'No matching download tasks', 'progress.probing': 'Detecting',
  'status.QUEUED': 'Queued', 'status.DOWNLOADING': 'Downloading', 'status.PAUSED': 'Paused',
  'status.COMPLETED': 'Completed', 'status.FAILED': 'Failed',
  'statusbar.total': 'Total Speed', 'statusbar.active': 'Active', 'statusbar.completed': 'Completed',
  'chart.title': 'Speed Chart', 'chart.hint': '(last 36 seconds)', 'chart.total': 'Total',
  'chart.selected': 'Selected', 'chart.expand': 'Expand ▲', 'chart.collapse': 'Collapse ▼',
  'chart.expandTitle': 'Expand chart', 'chart.collapseTitle': 'Collapse chart',
  'ctx.start': 'Start', 'ctx.pause': 'Pause', 'ctx.retry': 'Retry',
  'ctx.openFile': 'Open File', 'ctx.openDir': 'Open Containing Folder', 'ctx.delete': 'Delete Task',
  'dlg.newTitle': 'New Download Task', 'dlg.url': 'Download URL', 'dlg.urlPlaceholder': 'https://example.com/file.zip',
  'dlg.name': 'Save as (optional)', 'dlg.namePlaceholder': 'Leave blank to detect the filename',
  'dlg.connections': 'Connections (1-16)',
  'dlg.hint': 'IDM-style multi-threaded segmented download; pause and resume without losing progress.',
  'dlg.cancel': 'Cancel', 'dlg.start': 'Start Download', 'dlg.ok': 'OK',
  'about.title': 'About OpenIDM',
  'about.line1': 'OpenIDM 0.1 — built with Rust, Tauri and Vue.',
  'about.line2': 'Multi-connection segmented download, resume, pause/continue, live speed chart, task search and state persistence.',
  'about.line3': 'Light / dark / system theme; closing the window hides to the system tray, right-click the tray icon to quit.',
  'delete.title': 'Delete Task',
  'delete.message': 'Are you sure you want to delete "{name}"?',
  'delete.checkbox': 'Also delete the file on disk',
  'delete.hint': 'The incomplete .part file is always removed. The option above only affects the finished file.',
  'delete.confirm': 'Confirm',
  'time.h': 'h', 'time.m': 'm', 'time.s': 's',
  // Rust 托盘菜单
  'tray.show': 'Show Main Window', 'tray.hide': 'Hide to System Tray',
  'tray.theme': 'Toggle Dark / Light Mode', 'tray.quit': 'Quit',
  'tray.tooltip': 'OpenIDM - Download Manager',
};

const zhCN = {
  'window.title': 'OpenIDM - 下载管理器',
  'app.sub': '网络下载管理器',
  'notice.ready': '就绪',
  'notice.error': '错误：{msg}',
  'notice.done': '操作已完成',
  'notice.added': '下载任务已添加',
  'notice.deleted': '任务已删除',
  'notice.deletedFile': '任务及本地文件已删除',
  'notice.single': '当前版本支持单选，请点击任务行选择',
  'titlebar.defaultDir': '默认目录：{dir}',
  'theme.light': '浅色',
  'theme.dark': '夜间',
  'theme.toLight': '切换到浅色模式 (Ctrl+D)',
  'theme.toDark': '切换到夜间模式 (Ctrl+D)',
  'theme.buttonLight': '☀ 浅色',
  'theme.buttonDark': '☾ 夜间',
  'lang.label': '语言',
  'lang.auto': '跟随系统',
  'lang.title': '切换界面语言',
  'menu.file': '文件(F)', 'menu.edit': '编辑(E)', 'menu.task': '任务(T)',
  'menu.view': '视图(V)', 'menu.tools': '工具(O)', 'menu.help': '帮助(H)',
  'menu.new': '新建下载...', 'menu.clearCompleted': '清除已完成任务',
  'menu.hideWindow': '隐藏到系统托盘', 'menu.quit': '退出 OpenIDM', 'menu.about': '关于 OpenIDM',
  'menu.selectAll': '全选', 'menu.focusSearch': '搜索文件名',
  'menu.startSelected': '开始选中任务', 'menu.pauseSelected': '暂停选中任务',
  'menu.deleteSelected': '删除选中任务', 'menu.retrySelected': '重新下载选中任务',
  'menu.startAll': '全部开始', 'menu.pauseAll': '全部暂停',
  'menu.themeLight': '浅色模式', 'menu.themeDark': '夜间模式', 'menu.themeSystem': '跟随系统',
  'menu.toggleTheme': '切换主题', 'menu.language': '界面语言',
  'menu.openDir': '打开下载文件夹', 'menu.openSelectedDir': '打开选中任务所在目录',
  'menu.openFile': '打开已完成文件',
  'tool.new': '＋ 新建下载', 'tool.start': '▶ 开始', 'tool.pause': '⏸ 暂停',
  'tool.delete': '✕ 删除', 'tool.startAll': '▶▶ 全部开始', 'tool.pauseAll': '⏸⏸ 全部暂停',
  'tool.clearCompleted': '⌫ 清除已完成', 'tool.openDir': '📁 打开目录',
  'side.title': '下载分类', 'side.all': '全部任务', 'side.active': '正在下载',
  'side.completed': '已完成', 'side.failed': '失败', 'side.multithread': '多线程分段下载',
  'search.label': '搜索', 'search.placeholder': '按文件名或地址筛选', 'search.count': '{n} 个任务',
  'col.name': '文件名', 'col.size': '大小', 'col.progress': '进度',
  'col.speed': '速度', 'col.eta': '剩余时间', 'col.status': '状态',
  'table.empty': '没有符合条件的下载任务', 'progress.probing': '探测中',
  'status.QUEUED': '等待中', 'status.DOWNLOADING': '正在下载', 'status.PAUSED': '已暂停',
  'status.COMPLETED': '已完成', 'status.FAILED': '失败',
  'statusbar.total': '总速度', 'statusbar.active': '活动', 'statusbar.completed': '完成',
  'chart.title': '速度波形图', 'chart.hint': '（最近 36 秒）', 'chart.total': '总速度',
  'chart.selected': '选中任务', 'chart.expand': '展开 ▲', 'chart.collapse': '折叠 ▼',
  'chart.expandTitle': '展开波形图', 'chart.collapseTitle': '折叠波形图',
  'ctx.start': '开始', 'ctx.pause': '暂停', 'ctx.retry': '重新下载',
  'ctx.openFile': '打开文件', 'ctx.openDir': '打开所在目录', 'ctx.delete': '删除任务',
  'dlg.newTitle': '新建下载任务', 'dlg.url': '下载地址', 'dlg.urlPlaceholder': 'https://example.com/file.zip',
  'dlg.name': '保存文件名（可选）', 'dlg.namePlaceholder': '留空则自动识别文件名',
  'dlg.connections': '下载连接数（1-16）',
  'dlg.hint': 'IDM 风格多线程分段下载；暂停后可继续，已下载部分不会丢失。',
  'dlg.cancel': '取消', 'dlg.start': '开始下载', 'dlg.ok': '确定',
  'about.title': '关于 OpenIDM',
  'about.line1': 'OpenIDM 0.1 — 使用 Rust、Tauri 与 Vue 实现。',
  'about.line2': '支持多连接分段下载、断点续传、暂停/继续、实时速度波形图、任务搜索与状态持久化。',
  'about.line3': '提供浅色 / 夜间 / 跟随系统主题；关闭窗口会隐藏到系统托盘，右键托盘图标可完全退出。',
  'delete.title': '删除任务',
  'delete.message': '确定要删除任务「{name}」吗？',
  'delete.checkbox': '同时删除在硬盘上的文件',
  'delete.hint': '未完成的 .part 临时文件始终会被清理，此选项仅影响已下载完成的文件。',
  'delete.confirm': '确认',
  'time.h': '小时', 'time.m': '分', 'time.s': '秒',
  'tray.show': '显示主窗口', 'tray.hide': '隐藏到系统托盘',
  'tray.theme': '切换夜间 / 浅色模式', 'tray.quit': '完全退出',
  'tray.tooltip': 'OpenIDM - 下载管理器',
};

const zhTW = {
  'window.title': 'OpenIDM - 下載管理員',
  'app.sub': '網路下載管理員',
  'notice.ready': '就緒',
  'notice.error': '錯誤：{msg}',
  'notice.done': '操作已完成',
  'notice.added': '下載任務已新增',
  'notice.deleted': '任務已刪除',
  'notice.deletedFile': '任務及本機檔案已刪除',
  'notice.single': '目前版本支援單選，請點擊任務列選取',
  'titlebar.defaultDir': '預設目錄：{dir}',
  'theme.light': '淺色',
  'theme.dark': '夜間',
  'theme.toLight': '切換到淺色模式 (Ctrl+D)',
  'theme.toDark': '切換到夜間模式 (Ctrl+D)',
  'theme.buttonLight': '☀ 淺色',
  'theme.buttonDark': '☾ 夜間',
  'lang.label': '語言',
  'lang.auto': '跟隨系統',
  'lang.title': '切換介面語言',
  'menu.file': '檔案(F)', 'menu.edit': '編輯(E)', 'menu.task': '任務(T)',
  'menu.view': '檢視(V)', 'menu.tools': '工具(O)', 'menu.help': '說明(H)',
  'menu.new': '新增下載...', 'menu.clearCompleted': '清除已完成任務',
  'menu.hideWindow': '隱藏到系統托盤', 'menu.quit': '結束 OpenIDM', 'menu.about': '關於 OpenIDM',
  'menu.selectAll': '全選', 'menu.focusSearch': '搜尋檔名',
  'menu.startSelected': '開始選取任務', 'menu.pauseSelected': '暫停選取任務',
  'menu.deleteSelected': '刪除選取任務', 'menu.retrySelected': '重新下載選取任務',
  'menu.startAll': '全部開始', 'menu.pauseAll': '全部暫停',
  'menu.themeLight': '淺色模式', 'menu.themeDark': '夜間模式', 'menu.themeSystem': '跟隨系統',
  'menu.toggleTheme': '切換主題', 'menu.language': '介面語言',
  'menu.openDir': '開啟下載資料夾', 'menu.openSelectedDir': '開啟選取任務所在目錄',
  'menu.openFile': '開啟已完成檔案',
  'tool.new': '＋ 新增下載', 'tool.start': '▶ 開始', 'tool.pause': '⏸ 暫停',
  'tool.delete': '✕ 刪除', 'tool.startAll': '▶▶ 全部開始', 'tool.pauseAll': '⏸⏸ 全部暫停',
  'tool.clearCompleted': '⌫ 清除已完成', 'tool.openDir': '📁 開啟目錄',
  'side.title': '下載分類', 'side.all': '全部任務', 'side.active': '正在下載',
  'side.completed': '已完成', 'side.failed': '失敗', 'side.multithread': '多執行緒分段下載',
  'search.label': '搜尋', 'search.placeholder': '依檔名或網址篩選', 'search.count': '{n} 個任務',
  'col.name': '檔名', 'col.size': '大小', 'col.progress': '進度',
  'col.speed': '速度', 'col.eta': '剩餘時間', 'col.status': '狀態',
  'table.empty': '沒有符合條件的下載任務', 'progress.probing': '偵測中',
  'status.QUEUED': '等待中', 'status.DOWNLOADING': '正在下載', 'status.PAUSED': '已暫停',
  'status.COMPLETED': '已完成', 'status.FAILED': '失敗',
  'statusbar.total': '總速度', 'statusbar.active': '活動', 'statusbar.completed': '完成',
  'chart.title': '速度波形圖', 'chart.hint': '（最近 36 秒）', 'chart.total': '總速度',
  'chart.selected': '選取任務', 'chart.expand': '展開 ▲', 'chart.collapse': '收合 ▼',
  'chart.expandTitle': '展開波形圖', 'chart.collapseTitle': '收合波形圖',
  'ctx.start': '開始', 'ctx.pause': '暫停', 'ctx.retry': '重新下載',
  'ctx.openFile': '開啟檔案', 'ctx.openDir': '開啟所在目錄', 'ctx.delete': '刪除任務',
  'dlg.newTitle': '新增下載任務', 'dlg.url': '下載網址', 'dlg.urlPlaceholder': 'https://example.com/file.zip',
  'dlg.name': '儲存檔名（選填）', 'dlg.namePlaceholder': '留空則自動辨識檔名',
  'dlg.connections': '下載連線數（1-16）',
  'dlg.hint': 'IDM 風格多執行緒分段下載；暫停後可繼續，已下載部分不會遺失。',
  'dlg.cancel': '取消', 'dlg.start': '開始下載', 'dlg.ok': '確定',
  'about.title': '關於 OpenIDM',
  'about.line1': 'OpenIDM 0.1 — 使用 Rust、Tauri 與 Vue 實作。',
  'about.line2': '支援多連線分段下載、斷點續傳、暫停/繼續、即時速度波形圖、任務搜尋與狀態保存。',
  'about.line3': '提供淺色 / 夜間 / 跟隨系統主題；關閉視窗會隱藏到系統托盤，右鍵托盤圖示可完全結束。',
  'delete.title': '刪除任務',
  'delete.message': '確定要刪除任務「{name}」嗎？',
  'delete.checkbox': '同時刪除硬碟上的檔案',
  'delete.hint': '未完成的 .part 暫存檔一律會清除，此選項只影響已完成下載的檔案。',
  'delete.confirm': '確認',
  'time.h': '小時', 'time.m': '分', 'time.s': '秒',
  'tray.show': '顯示主視窗', 'tray.hide': '隱藏到系統托盤',
  'tray.theme': '切換夜間 / 淺色模式', 'tray.quit': '完全結束',
  'tray.tooltip': 'OpenIDM - 下載管理員',
};

export const MESSAGES = { en, 'zh-CN': zhCN, 'zh-TW': zhTW };

export function t(key, params = {}) {
  const template = MESSAGES[locale.lang]?.[key] ?? en[key] ?? key;
  return String(template).replace(/\{(\w+)\}/g, (_, name) => String(params[name] ?? `{${name}}`));
}

export function detectLocale() {
  const candidates = navigator.languages?.length ? navigator.languages : [navigator.language || ''];
  for (const raw of candidates) {
    const tag = String(raw || '').toLowerCase();
    if (!tag.startsWith('zh')) continue;
    return /hant|tw|hk|mo/.test(tag) ? 'zh-TW' : 'zh-CN';
  }
  return 'en';
}

export function applyLocale(mode = locale.mode) {
  locale.mode = mode;
  locale.lang = mode === 'auto' ? detectLocale() : mode;
  document.documentElement.lang = locale.lang;
  document.title = t('window.title');
}

export function setLocale(mode) {
  if (!LOCALE_MODES.includes(mode)) return;
  localStorage.setItem(LOCALE_KEY, mode);
  applyLocale(mode);
}

export function initLocale() {
  const saved = localStorage.getItem(LOCALE_KEY);
  applyLocale(LOCALE_MODES.includes(saved) ? saved : 'en');
  const onSystemChange = () => { if (locale.mode === 'auto') applyLocale('auto'); };
  if (navigator.languages?.addEventListener) navigator.languages.addEventListener('languagechange', onSystemChange);
  else window.addEventListener?.('languagechange', onSystemChange);
}
