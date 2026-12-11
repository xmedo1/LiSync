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
  | { kind: "unexpected"; detail: string };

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
      return `${fileName(error.path)} no longer exists. Was it moved or deleted?`;
    case "noPermission":
      return `LiSync has no permission to use ${fileName(error.path)}.`;
    case "cantRead":
      return `Could not read ${fileName(error.path)}. (${error.detail})`;
    case "cantWrite":
      return `Could not save ${fileName(error.path)}. (${error.detail})`;
    case "unsupportedAudio":
      return `This audio file is damaged or in a format LiSync can't play. (${error.detail})`;
    case "noSoundOutput":
      return `No sound output found. Are speakers or headphones connected? (${error.detail})`;
    case "damaged":
      return `${fileName(error.path)} is damaged. (${error.detail})`;
    case "badSession":
      return `Could not bring back the last song. (${error.detail})`;
    case "noAudioFile":
      return "Open an audio file first.";
    case "unexpected":
      return `Something went wrong. (${error.detail})`;
  }
}

export function describeDamagedSettings(copy: string | null): string {
  const started = "The settings file was damaged, so LiSync started with the default settings.";
  if (copy === null) {
    return started;
  }
  return `${started} The old file is kept as ${fileName(copy)}.`;
}