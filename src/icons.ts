// The file type icons of the tree and the tabs: a Lucide icon and a theme colour for each
// language. Settings can turn them off (`ui.tree_icons`, `ui.tab_icons`).

/** The Lucide icon of a file type and its colour class. */
export type FileIcon = {
  name: "file" | "fileCode" | "fileJson" | "fileText" | "fileTerminal" | "fileCog";
  class: string;
};

const code = (cls: string): FileIcon => ({ name: "fileCode", class: cls });
const cog: FileIcon = { name: "fileCog", class: "text-muted-foreground" };

/** The icon of each language name of `editor::syntax::language_name`. */
const BY_LANG: Record<string, FileIcon> = {
  rust: code("text-code-number"),
  python: code("text-code-type"),
  javascript: code("text-code-type"),
  typescript: code("text-code-function"),
  tsx: code("text-code-function"),
  go: code("text-code-function"),
  c: code("text-code-function"),
  cpp: code("text-code-function"),
  java: code("text-code-number"),
  ruby: code("text-destructive"),
  lua: code("text-code-function"),
  html: code("text-code-number"),
  css: code("text-code-function"),
  xml: code("text-code-number"),
  zig: code("text-code-number"),
  php: code("text-code-keyword"),
  json: { name: "fileJson", class: "text-code-type" },
  markdown: { name: "fileText", class: "text-muted-foreground" },
  bash: { name: "fileTerminal", class: "text-code-string" },
  toml: cog,
  yaml: cog,
  makefile: cog,
  dockerfile: cog,
};

/** A file with no known language. */
const PLAIN: FileIcon = { name: "file", class: "text-muted-foreground" };

/** The icon of a language name, or the plain file icon. */
export function fileIcon(lang: string): FileIcon {
  return BY_LANG[lang] ?? PLAIN;
}
