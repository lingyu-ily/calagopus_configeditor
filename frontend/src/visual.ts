export type FileType = string;
export type VisualField = {
  id: string;
  label: string;
  value: string | number | boolean;
  kind: "text" | "number" | "boolean";
  start?: number;
  end?: number;
  quote?: string;
  path?: (string | number)[];
};
export type VisualResult = { editable: boolean; fields: VisualField[]; reason?: string };

const lineTypes = new Set(["properties", "env", "ini", "cfg", "conf", "config"]);

function jsonFormatting(content: string): { value: unknown; indent: number; newline: string; trailing: string } | null {
  try {
    const value: unknown = JSON.parse(content);
    if (value === null || typeof value !== "object") return null;
    const newline = content.includes("\r\n") ? "\r\n" : "\n";
    const indent = content.match(/\r?\n( +)"/)?.[1].length ?? 0;
    const trailing = content.endsWith(newline) ? newline : "";
    const rendered = JSON.stringify(value, null, indent).replaceAll("\n", newline) + trailing;
    return rendered === content ? { value, indent, newline, trailing } : null;
  } catch {
    return null;
  }
}

function jsonFields(value: unknown, path: (string | number)[] = []): VisualField[] {
  if (Array.isArray(value)) return value.flatMap((item, index) => jsonFields(item, [...path, index]));
  if (value !== null && typeof value === "object") {
    return Object.entries(value).flatMap(([key, item]) => jsonFields(item, [...path, key]));
  }
  if (value === null || !["string", "number", "boolean"].includes(typeof value)) return [];
  return [{
    id: JSON.stringify(path), label: path.join(" › "), value: value as string | number | boolean,
    kind: typeof value === "boolean" ? "boolean" : typeof value === "number" ? "number" : "text",
    path,
  }];
}

export function parseVisual(content: string, type: FileType): VisualResult {
  if (type === "json") {
    const format = jsonFormatting(content);
    return format
      ? { editable: true, fields: jsonFields(format.value) }
      : { editable: false, fields: [], reason: "JSON 格式或排版無法安全保留，請使用原始碼模式。" };
  }
  if (!lineTypes.has(type)) return { editable: false, fields: [], reason: "此格式使用原始碼模式，以保留原有內容。" };

  const fields: VisualField[] = [];
  const seen = new Set<string>();
  let section = "";
  let offset = 0;
  const lines = content.match(/[^\n]*\n|[^\n]+$/g) ?? [];
  for (const segment of lines) {
    const body = segment.replace(/\r?\n$/, "");
    const trimmed = body.trim();
    if (!trimmed || trimmed.startsWith("#") || trimmed.startsWith(";") || (type !== "env" && trimmed.startsWith("//"))) {
      offset += segment.length;
      continue;
    }
    if (type === "ini" && /^\[[^\]\r\n]+\]$/.test(trimmed)) {
      section = trimmed.slice(1, -1);
      offset += segment.length;
      continue;
    }
    const match = /^(\s*([A-Za-z_][A-Za-z0-9_.-]*)\s*=\s*)(.*?)(\s*)$/.exec(body);
    if (!match || (type === "ini" && !section && trimmed.startsWith("["))) {
      return { editable: false, fields: [], reason: "存在無法安全解析的行，請使用原始碼模式。" };
    }
    const key = match[2];
    const id = `${section}\u0000${key}`;
    if (seen.has(id)) return { editable: false, fields: [], reason: "存在重複欄位，請使用原始碼模式。" };
    seen.add(id);
    let raw = match[3];
    let start = offset + match[1].length;
    let end = start + raw.length;
    let quote: string | undefined;
    if ((raw.startsWith('"') && raw.endsWith('"')) || (raw.startsWith("'") && raw.endsWith("'"))) {
      quote = raw[0];
      raw = raw.slice(1, -1);
      start++;
      end--;
    } else if (/(?:\s[#;]|\s\/\/)/.test(raw)) {
      return { editable: false, fields: [], reason: "存在行內註解，請使用原始碼模式。" };
    }
    const boolean = /^(true|false)$/i.test(raw);
    fields.push({
      id, label: section ? `${section} › ${key}` : key,
      value: boolean ? raw.toLowerCase() === "true" : raw,
      kind: boolean ? "boolean" : "text", start, end, quote,
    });
    offset += segment.length;
  }
  return { editable: true, fields };
}

export function applyVisualEdit(content: string, type: FileType, field: VisualField, value: string | number | boolean): string | null {
  if (type === "json") {
    const format = jsonFormatting(content);
    if (!format || !field.path) return null;
    if (field.kind === "number" && (typeof value !== "number" || !Number.isFinite(value))) return null;
    if (field.kind === "boolean" && typeof value !== "boolean") return null;
    const copy = structuredClone(format.value) as Record<string, unknown>;
    let target: unknown = copy;
    for (const part of field.path.slice(0, -1)) {
      if (typeof target !== "object" || target === null) return null;
      target = (target as Record<string, unknown>)[part];
    }
    if (typeof target !== "object" || target === null) return null;
    (target as Record<string, unknown>)[field.path.at(-1)!] = value;
    return JSON.stringify(copy, null, format.indent).replaceAll("\n", format.newline) + format.trailing;
  }
  if (field.start === undefined || field.end === undefined) return null;
  const next = String(value);
  if (/[\r\n\0]/.test(next) || (field.quote && next.includes(field.quote))) return null;
  if (type === "env" && !field.quote && /[\s#]/.test(next)) return null;
  if (type === "ini" && !field.quote && /[;#]/.test(next)) return null;
  const result = content.slice(0, field.start) + next + content.slice(field.end);
  return parseVisual(result, type).editable ? result : null;
}
