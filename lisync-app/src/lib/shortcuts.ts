import { saveSettings, settings } from "#lib/app.svelte.js";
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
  | "settings"
  | "help";

export const ACTIONS: { id: Action; label: string; keys: string; repeat?: boolean }[] = [
  { id: "playPause", label: "Play or pause", keys: "Space" },
  { id: "seekBack", label: "Seek back", keys: "ArrowLeft", repeat: true },
  { id: "seekForward", label: "Seek forward", keys: "ArrowRight", repeat: true },
  { id: "slower", label: "Slower", keys: "BracketLeft" },
  { id: "faster", label: "Faster", keys: "BracketRight" },
  { id: "stamp", label: "Stamp the line", keys: "Enter" },
  { id: "unstamp", label: "Take the last stamp back", keys: "Backspace" },
  { id: "previousLine", label: "Line to stamp up", keys: "ArrowUp", repeat: true },
  { id: "nextLine", label: "Line to stamp down", keys: "ArrowDown", repeat: true },
  { id: "playLine", label: "Play the line", keys: "P" },
  { id: "editLine", label: "Edit the line", keys: "F2" },
  { id: "insertLine", label: "Insert a line below", keys: "Ctrl+Enter" },
  { id: "splitLine", label: "Split the line while editing", keys: "Ctrl+Shift+S" },
  { id: "joinLines", label: "Join with the next line", keys: "Ctrl+J" },
  { id: "deleteLine", label: "Delete the line", keys: "Delete" },
  { id: "nudgeEarlier", label: "Move the time earlier", keys: "Alt+ArrowLeft", repeat: true },
  { id: "nudgeLater", label: "Move the time later", keys: "Alt+ArrowRight", repeat: true },
  {
    id: "shiftEarlier",
    label: "Move this and later times earlier",
    keys: "Alt+Shift+ArrowLeft",
    repeat: true,
  },
  {
    id: "shiftLater",
    label: "Move this and later times later",
    keys: "Alt+Shift+ArrowRight",
    repeat: true,
  },
  { id: "undo", label: "Undo", keys: "Ctrl+Z" },
  { id: "redo", label: "Redo", keys: "Ctrl+Shift+Z" },
  { id: "save", label: "Save LRC", keys: "Ctrl+S" },
  { id: "settings", label: "Settings", keys: "Ctrl+Comma" },
  { id: "help", label: "Keyboard shortcuts", keys: "Shift+Slash" },
];

export const GROUPS: { label: string; actions: Action[] }[] = [
  { label: "Playback", actions: ["playPause", "seekBack", "seekForward", "slower", "faster"] },
  {
    label: "Syncing, in the Sync tab",
    actions: ["stamp", "unstamp", "previousLine", "nextLine", "playLine"],
  },
  {
    label: "Lines, in the Sync tab",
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
  { label: "General", actions: ["undo", "redo", "save", "settings", "help"] },
];

const ALIASES: { id: Action; keys: string }[] = [{ id: "redo", keys: "Ctrl+Y" }];

export function labelOf(action: Action): string {
  return ACTIONS.find((item) => item.id === action)?.label ?? action;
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
  saveSettings();
  return takenFrom;
}

export function resetShortcuts() {
  settings.shortcuts = {};
  saveSettings();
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