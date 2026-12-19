/** localStorage, tolerating browsers where it is unavailable. */
export const storage = {
  get(key: string): string | null {
    try {
      return localStorage.getItem("cs-study." + key);
    } catch {
      return null;
    }
  },
  set(key: string, value: string): void {
    try {
      localStorage.setItem("cs-study." + key, value);
    } catch {
      // Not persisted.
    }
  },
  remove(key: string): void {
    try {
      localStorage.removeItem("cs-study." + key);
    } catch {
      // Nothing to remove.
    }
  },
};
