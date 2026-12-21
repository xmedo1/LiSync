import { t } from "#lib/i18n/index.svelte.js";

// Must match `AppError` in src-tauri/src/error.rs
type AppError =
  | { kind: "fileNotFound"; path: string }
  | { kind: "noPermission"; path: string }
  | { kind: "cantRead"; path: string; detail: string }
  | { kind: "cantWrite"; path: string; detail: string }
  | { kind: "unsupportedAudio"; detail: string }
  | { kind: "noSoundOutput"; detail: string }
  | { kind: "damaged"; path: string; detail: string }
  | { kind: "badSession"; detail: string }
  | { kind: "noAudioFile" }
  | { kind: "noConnection"; site: string; detail: string }
  | { kind: "serverError"; site: string; status: number }
  | { kind: "unexpected"; detail: string };

const TOO_MANY_REQUESTS = 429;

function isAppError(error: unknown): error is AppError {
  return typeof error === "object" && error !== null && "kind" in error;
}

function fileName(path: string) {
  return path.split(/[\\/]/).pop() ?? path;
}

export function describeError(error: unknown): string {
  if (!isAppError(error)) {
    return String(error);
  }
  switch (error.kind) {
    case "fileNotFound":
      return t("errorFileNotFound", { name: fileName(error.path) });
    case "noPermission":
      return t("errorNoPermission", { name: fileName(error.path) });
    case "cantRead":
      return t("errorCantRead", { name: fileName(error.path), detail: error.detail });
    case "cantWrite":
      return t("errorCantWrite", { name: fileName(error.path), detail: error.detail });
    case "unsupportedAudio":
      return t("errorUnsupportedAudio", { detail: error.detail });
    case "noSoundOutput":
      return t("errorNoSoundOutput", { detail: error.detail });
    case "damaged":
      return t("errorDamaged", { name: fileName(error.path), detail: error.detail });
    case "badSession":
      return t("errorBadSession", { detail: error.detail });
    case "noAudioFile":
      return t("errorNoAudioFile");
    case "noConnection":
      return t("errorNoConnection", { site: error.site, detail: error.detail });
    case "serverError":
      if (error.status === TOO_MANY_REQUESTS) {
        return t("errorTooManyRequests", { site: error.site });
      }
      return t("errorServer", { site: error.site, status: error.status });
    case "unexpected":
      return t("errorUnexpected", { detail: error.detail });
  }
}

export function describeDamagedSettings(copy: string | null): string {
  if (copy === null) {
    return t("settingsDamaged");
  }
  return `${t("settingsDamaged")} ${t("settingsDamagedCopy", { name: fileName(copy) })}`;
}
