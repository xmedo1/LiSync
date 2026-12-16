import { saveSettings, settings } from "#lib/app.svelte.js";
import { t, type Key } from "#lib/i18n/index.svelte.js";
export type Action =
  | "playPause"
  | "seekBack"
  | "seekForward"
  | "slower"
  | "faster"
  | "stamp"
  | "unstamp"
  | "previousLine"
  | "nextLine"
  | "playLine"
  | "editLine"
  | "insertLine"
  | "splitLine"
  | "joinLines"
  | "deleteLine"
  | "nudgeEarlier"
  | "nudgeLater"
  | "shiftEarlier"
  | "shiftLater"
  | "undo"
  | "redo"
  | "save"
  | "folder"
  | "settings"
  | "help";

export const ACTIONS: { id: Action; label: Key; keys: string; repeat?: boolean }[] = [
  { id: "playPause", label: "actionPlayPause", keys: "Space" },
  { id: "seekBack", label: "actionSeekBack", keys: "ArrowLeft", repeat: true },
  { id: "seekForward", label: "actionSeekForward", keys: "ArrowRight", repeat: true },
  { id: "slower", label: "actionSlower", keys: "BracketLeft" },
  { id: "faster", label: "actionFaster", keys: "BracketRight" },
  { id: "stamp", label: "actionStamp", keys: "Enter" },
  { id: "unstamp", label: "actionUnstamp", keys: "Backspace" },
  { id: "previousLine", label: "actionPreviousLine", keys: "ArrowUp", repeat: true },
  { id: "nextLine", label: "actionNextLine", keys: "ArrowDown", repeat: true },
  { id: "playLine", label: "actionPlayLine", keys: "P" },
  { id: "editLine", label: "actionEditLine", keys: "F2" },
  { id: "insertLine", label: "actionInsertLine", keys: "Ctrl+Enter" },
  { id: "splitLine", label: "actionSplitLine", keys: "Ctrl+Shift+S" },
  { id: "joinLines", label: "actionJoinLines", keys: "Ctrl+J" },
  { id: "deleteLine", label: "actionDeleteLine", keys: "Delete" },
  { id: "nudgeEarlier", label: "actionNudgeEarlier", keys: "Alt+ArrowLeft", repeat: true },
  { id: "nudgeLater", label: "actionNudgeLater", keys: "Alt+ArrowRight", repeat: true },
  {
    id: "shiftEarlier",
    label: "actionShiftEarlier",
    keys: "Alt+Shift+ArrowLeft",
    repeat: true,
  },
  {
    id: "shiftLater",
    label: "actionShiftLater",
    keys: "Alt+Shift+ArrowRight",
    repeat: true,
  },
  { id: "undo", label: "actionUndo", keys: "Ctrl+Z" },
  { id: "redo", label: "actionRedo", keys: "Ctrl+Shift+Z" },
  { id: "save", label: "actionSave", keys: "Ctrl+S" },
  { id: "folder", label: "actionFolder", keys: "Ctrl+B" },
  { id: "settings", label: "actionSettings", keys: "Ctrl+Comma" },
  { id: "help", label: "actionHelp", keys: "Shift+Slash" },
];

export const GROUPS: { label: Key; actions: Action[] }[] = [
  { label: "groupPlayback", actions: ["playPause", "seekBack", "seekForward", "slower", "faster"] },
  {
    label: "groupSyncing",
    actions: ["stamp", "unstamp", "previousLine", "nextLine", "playLine"],
  },
  {
    label: "groupLines",
    actions: [
      "editLine",
      "insertLine",
      "splitLine",
      "joinLines",
      "deleteLine",
      "nudgeEarlier",
      "nudgeLater",
      "shiftEarlier",
      "shiftLater",
    ],
  },
  { label: "groupGeneral", actions: ["undo", "redo", "save", "folder", "settings", "help"] },
];

const ALIASES: { id: Action; keys: string }[] = [{ id: "redo", keys: "Ctrl+Y" }];

export function labelOf(action: Action): string {
  const label = ACTIONS.find((item) => item.id === action)?.label;
  return label === undefined ? action : t(label);
}

export function defaultKeysOf(action: Action): string {
  return ACTIONS.find((item) => item.id === action)?.keys ?? "";
}

export function keysOf(action: Action): string {
  return settings.shortcuts[action] ?? defaultKeysOf(action);
}

export function actionOf(keys: string): Action | null {
  const action = ACTIONS.find((item) => keysOf(item.id) === keys);
  if (action) {
    return action.id;
  }
  return ALIASES.find((alias) => alias.keys === keys)?.id ?? null;
}

const RESERVED = [
  "Tab",
  "Shift+Tab",
  "Escape",
  "Ctrl+Equal",
  "Ctrl+Shift+Equal",
  "Ctrl+Minus",
  "Ctrl+0",
  "Ctrl+NumpadAdd",
  "Ctrl+NumpadSubtract",
  "Ctrl+Numpad0",
];

export function isReserved(keys: string): boolean {
  return RESERVED.includes(keys);
}

export function setShortcut(action: Action, keys: string): Action | null {
  let takenFrom: Action | null = null;
  for (const other of ACTIONS) {
    if (other.id !== action && keysOf(other.id) === keys) {
      settings.shortcuts[other.id] = "";
      takenFrom = other.id;
    }
  }
  settings.shortcuts[action] = keys;
  forgetDefaults();
  void saveSettings();
  return takenFrom;
}

export function resetShortcuts() {
  settings.shortcuts = {};
  void saveSettings();
}

function forgetDefaults() {
  for (const action of ACTIONS) {
    if (settings.shortcuts[action.id] === action.keys) {
      delete settings.shortcuts[action.id];
    }
  }
}

export function repeats(action: Action): boolean {
  return ACTIONS.find((item) => item.id === action)?.repeat ?? false;
}

const MODIFIERS = ["Control", "Shift", "Alt", "Meta", "AltGraph"];

export function keysOfEvent(event: KeyboardEvent): string | null {
  if (MODIFIERS.includes(event.key)) {
    return null;
  }
  let key = event.code;
  if (/^Key[A-Z]$/.test(event.code)) {
    key = /^[a-z]$/i.test(event.key) ? event.key.toUpperCase() : event.code.slice(3);
  } else if (/^Digit\d$/.test(event.code)) {
    key = event.code.slice(5);
  }
  const parts: string[] = [];
  if (event.ctrlKey || event.metaKey) {
    parts.push("Ctrl");
  }
  if (event.altKey) {
    parts.push("Alt");
  }
  if (event.shiftKey) {
    parts.push("Shift");
  }
  parts.push(key);
  return parts.join("+");
}

const KEY_LABELS: Record<string, string> = {
  ArrowLeft: "←",
  ArrowRight: "→",
  ArrowUp: "↑",
  ArrowDown: "↓",
  BracketLeft: "[",
  BracketRight: "]",
  Comma: ",",
  Period: ".",
  Slash: "/",
  Backslash: "\\",
  Semicolon: ";",
  Quote: "'",
  Minus: "-",
  Equal: "=",
  Backquote: "`",
};

export function keyLabels(keys: string): string[] {
  if (keys === "") {
    return [];
  }
  if (keys === "Shift+Slash") {
    return ["?"];
  }
  return keys.split("+").map((key) => KEY_LABELS[key] ?? key);
}

export function keysText(action: Action): string {
  return keyLabels(keysOf(action)).join("+");
}

export function withKeys(text: string, action: Action): string {
  const keys = keysText(action);
  return keys === "" ? text : `${text} (${keys})`;
}
