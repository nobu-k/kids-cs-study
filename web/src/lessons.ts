/** The content bundle (lessons.json) built by //content:lessons. */

export interface LessonBundle {
  version: number;
  lessons: Lesson[];
}

export interface Lesson {
  id: string;
  title: string;
  summary: string;
  /** The lesson description, rendered from Markdown at build time. */
  descriptionHtml: string;
  /** Code keyed by language id ("python", "rust", ...). */
  code: Record<string, string>;
  /** Default standard input for the programs. */
  stdin: string;
}

/** The lessons.json format version this UI understands (see //tools/content_bundler). */
const FORMAT_VERSION = 1;

export async function loadLessons(url: string): Promise<Lesson[]> {
  const response = await fetch(url, { cache: "no-cache" });
  if (!response.ok) {
    throw new Error("Failed to load " + url + ": HTTP " + response.status);
  }
  const bundle = (await response.json()) as LessonBundle;
  if (bundle.version !== FORMAT_VERSION) {
    throw new Error("Unsupported lessons.json version " + bundle.version);
  }
  if (bundle.lessons.length === 0) {
    throw new Error("lessons.json contains no lessons");
  }
  return bundle.lessons;
}
