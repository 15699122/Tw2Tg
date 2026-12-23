import type { ThemePreference } from "../types/generated/index.ts";

export interface ThemeRootElement {
  dataset: { theme?: string };
  style: { colorScheme: string };
}

export interface LoadThemePreferenceResult {
  preference: ThemePreference;
  message: string;
}

export function normalizeThemePreference(value: unknown): ThemePreference {
  return value === "light" || value === "dark" ? value : "system";
}

export function applyThemePreference(root: ThemeRootElement, preference: unknown): ThemePreference {
  const theme = normalizeThemePreference(preference);
  if (theme === "system") {
    delete root.dataset.theme;
    root.style.colorScheme = "light dark";
  } else {
    root.dataset.theme = theme;
    root.style.colorScheme = theme;
  }
  return theme;
}

export async function loadThemePreference(
  readPreference: () => Promise<unknown>,
): Promise<LoadThemePreferenceResult> {
  try {
    return { preference: normalizeThemePreference(await readPreference()), message: "" };
  } catch (reason: unknown) {
    return { preference: "system", message: `主题设置加载失败：${String(reason)}` };
  }
}
