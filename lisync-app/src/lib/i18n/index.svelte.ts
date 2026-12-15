import { en } from "#lib/i18n/en.js";
import { pl } from "#lib/i18n/pl.js";

export type Plural = { [form in Intl.LDMLPluralRule]?: string } & { other: string };
export type Key = keyof typeof en;
export type Messages = Record<Key, string | Plural>;

export const LANGUAGES: { code: string; name: string; messages: Messages }[] = [
  { code: "en", name: "English", messages: en },
  { code: "pl", name: "Polski", messages: pl },
];

const current = $state({ code: "en" });

// "system" follows the system's language when LiSync has it, and English when not
export function setLanguage(setting: string) {
  const code = setting === "system" ? systemLanguage() : setting;
  current.code = LANGUAGES.some((language) => language.code === code) ? code : "en";
  document.documentElement.lang = current.code;
}

function systemLanguage(): string {
  for (const tag of navigator.languages) {
    const code = tag.split("-")[0];
    if (LANGUAGES.some((language) => language.code === code)) {
      return code;
    }
  }
  return "en";
}

// What the Rust side shows in its own dialogs; must match `Texts` in src-tauri/src/texts.rs
const DIALOG_TEXTS: Key[] = [
  "saveAnywayTitle",
  "linesWithoutTime",
  "linesOutOfOrder",
  "saveAnyway",
  "cancel",
  "replaceTitle",
  "replaceMessage",
  "replace",
  "unsavedTitle",
  "unsavedMessage",
  "save",
  "dontSave",
  "unsyncedTitle",
  "unsyncedMessage",
  "close",
  "lrcFoundTitle",
  "lrcFoundMessage",
  "txtFoundTitle",
  "txtFoundMessage",
  "open",
  "notNow",
  "audioFiles",
  "lyricsFiles",
];

export function dialogTexts(): Record<string, string> {
  const texts: Record<string, string> = {};
  for (const key of DIALOG_TEXTS) {
    texts[key] = t(key);
  }
  return texts;
}

export function formatNumber(value: number, options?: Intl.NumberFormatOptions): string {
  return new Intl.NumberFormat(current.code, options).format(value);
}

export function t(key: Key, values: Record<string, string | number> = {}): string {
  const messages: Messages =
    LANGUAGES.find((language) => language.code === current.code)?.messages ?? en;
  const message = messages[key];
  let text: string;
  if (typeof message === "string") {
    text = message;
  } else {
    const form = new Intl.PluralRules(current.code).select(Number(values.count ?? 0));
    text = message[form] ?? message.other;
  }
  return text.replace(/\{(\w+)\}/g, (placeholder, name: string) => {
    const value = values[name];
    if (value === undefined) {
      return placeholder;
    }
    return typeof value === "number" ? formatNumber(value) : value;
  });
}
