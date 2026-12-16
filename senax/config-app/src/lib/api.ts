/**
 * API の URL を組み立てるタグ付きテンプレート。
 * 埋め込んだ値はパスセグメントとして encodeURIComponent される。
 *
 *   apiUrl`/api/models/${db}/${group}`
 */
export function apiUrl(
  strings: TemplateStringsArray,
  ...values: unknown[]
): string {
  return strings.reduce(
    (acc, s, i) =>
      acc + s + (i < values.length ? encodeURIComponent(String(values[i])) : ""),
    "",
  );
}
