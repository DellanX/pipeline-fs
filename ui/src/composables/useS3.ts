export type S3Entry = {
  name: string;
  key: string;
  kind: 'file' | 'directory';
  size?: number;
  lastModified?: string;
};

const S3_BASE = `${import.meta.env.VITE_API_URL ?? ''}/s3`;
export const DEFAULT_BUCKET = 'default';

function normalizePrefix(prefix: string): string {
  if (!prefix) return '';
  return prefix.replace(/^[/]+/, '');
}

function encodeKey(key: string): string {
  // Preserve path separators but encode each segment.
  return key
    .split('/')
    .map((part) => encodeURIComponent(part))
    .join('/');
}

function getDirectChildrenByLocalName(parent: Element | Document, localName: string): Element[] {
  const out: Element[] = [];
  const nodes = parent.getElementsByTagNameNS('*', localName);
  if (nodes && nodes.length) {
    for (let i = 0; i < nodes.length; i++) out.push(nodes[i] as Element);
    return out;
  }
  // Fallback for non-namespaced XML
  const fallback = parent.getElementsByTagName(localName);
  for (let i = 0; i < fallback.length; i++) out.push(fallback[i] as Element);
  return out;
}

function firstText(parent: Element, localName: string): string {
  const nodes = getDirectChildrenByLocalName(parent, localName);
  return nodes[0]?.textContent ?? '';
}

function parseListXml(xmlText: string, prefix: string): S3Entry[] {
  const doc = new DOMParser().parseFromString(xmlText, 'application/xml');
  const parserError = doc.querySelector('parsererror');
  if (parserError) {
    throw new Error('Failed to parse S3 listing response');
  }

  const entries: S3Entry[] = [];
  const seen = new Set<string>();

  const prefixes = getDirectChildrenByLocalName(doc, 'CommonPrefixes');
  for (const item of prefixes) {
    const p = firstText(item, 'Prefix');
    if (!p) continue;
    const clean = p.endsWith('/') ? p.slice(0, -1) : p;
    const name = clean.slice(prefix.length).replace(/^[/]+/, '');
    if (!name || seen.has(`d:${clean}`)) continue;
    seen.add(`d:${clean}`);
    entries.push({ name, key: clean, kind: 'directory' });
  }

  const contents = getDirectChildrenByLocalName(doc, 'Contents');
  for (const item of contents) {
    const key = firstText(item, 'Key');
    if (!key) continue;
    // Skip the prefix itself / folder markers
    if (key === prefix || key === `${prefix}/`) continue;
    const name = key.slice(prefix.length).replace(/^[/]+/, '');
    if (!name || name.includes('/')) continue; // belongs to a deeper prefix
    if (seen.has(`f:${key}`)) continue;
    seen.add(`f:${key}`);
    const sizeText = firstText(item, 'Size');
    const lastModified = firstText(item, 'LastModified') || undefined;
    const size = sizeText ? Number(sizeText) : undefined;
    entries.push({ name, key, kind: 'file', size, lastModified });
  }

  // Sort: dirs first, then files, alpha
  entries.sort((a, b) => {
    if (a.kind !== b.kind) return a.kind === 'directory' ? -1 : 1;
    return a.name.localeCompare(b.name);
  });

  return entries;
}

export async function listS3(
  prefix = '',
  bucket = DEFAULT_BUCKET,
  opts?: { delimiter?: string; recursive?: boolean },
): Promise<S3Entry[]> {
  const cleanPrefix = normalizePrefix(prefix);
  const delimiter = opts?.recursive ? '' : (opts?.delimiter ?? '/');
  const params = new URLSearchParams({ 'list-type': '2' });
  if (delimiter) params.set('delimiter', delimiter);
  if (cleanPrefix) params.set('prefix', cleanPrefix.endsWith('/') ? cleanPrefix : `${cleanPrefix}/`);
  const url = `${S3_BASE}/${encodeURIComponent(bucket)}?${params.toString()}`;
  const res = await fetch(url);
  if (!res.ok) {
    const text = await res.text().catch(() => '');
    throw new Error(`S3 list failed (${res.status})${text ? `: ${text.slice(0, 200)}` : ''}`);
  }
  const xml = await res.text();
  const effectivePrefix = cleanPrefix ? (cleanPrefix.endsWith('/') ? cleanPrefix : `${cleanPrefix}/`) : '';
  const entries = parseListXml(xml, effectivePrefix);
  // For recursive (no delimiter) listings, CommonPrefixes won't appear; entries are files.
  return entries;
}

export async function getS3Object(key: string, bucket = DEFAULT_BUCKET): Promise<Blob> {
  const url = downloadS3Url(key, bucket);
  const res = await fetch(url);
  if (!res.ok) {
    const text = await res.text().catch(() => '');
    throw new Error(`Download failed (${res.status})${text ? `: ${text.slice(0, 200)}` : ''}`);
  }
  return await res.blob();
}

export async function putS3Object(key: string, body: Blob | Uint8Array | string, bucket = DEFAULT_BUCKET): Promise<void> {
  const url = `${S3_BASE}/${encodeURIComponent(bucket)}/${encodeKey(normalizePrefix(key))}`;
  const res = await fetch(url, { method: 'PUT', body: body as any });
  if (!res.ok) {
    const text = await res.text().catch(() => '');
    throw new Error(`Put failed (${res.status})${text ? `: ${text.slice(0, 200)}` : ''}`);
  }
}

export async function uploadS3(file: File, prefix = '', bucket = DEFAULT_BUCKET): Promise<void> {
  const cleanPrefix = normalizePrefix(prefix);
  const base = cleanPrefix ? (cleanPrefix.endsWith('/') ? cleanPrefix : `${cleanPrefix}/`) : '';
  const key = `${base}${file.name}`;
  const url = `${S3_BASE}/${encodeURIComponent(bucket)}/${encodeKey(key)}`;
  const res = await fetch(url, {
    method: 'PUT',
    body: file,
  });
  if (!res.ok) {
    const text = await res.text().catch(() => '');
    throw new Error(`Upload failed (${res.status})${text ? `: ${text.slice(0, 200)}` : ''}`);
  }
}

export async function deleteS3(key: string, bucket = DEFAULT_BUCKET): Promise<void> {
  const url = `${S3_BASE}/${encodeURIComponent(bucket)}/${encodeKey(normalizePrefix(key))}`;
  const res = await fetch(url, { method: 'DELETE' });
  if (!res.ok) {
    const text = await res.text().catch(() => '');
    throw new Error(`Delete failed (${res.status})${text ? `: ${text.slice(0, 200)}` : ''}`);
  }
}

export async function createFolderS3(name: string, prefix = '', bucket = DEFAULT_BUCKET): Promise<void> {
  const cleanPrefix = normalizePrefix(prefix);
  const base = cleanPrefix ? (cleanPrefix.endsWith('/') ? cleanPrefix : `${cleanPrefix}/`) : '';
  const cleanName = name.trim().replace(/^[/]+|[/]+$/g, '');
  if (!cleanName) throw new Error('Folder name is required');
  const key = `${base}${cleanName}/`;
  const url = `${S3_BASE}/${encodeURIComponent(bucket)}/${encodeKey(key)}`;
  const res = await fetch(url, { method: 'PUT', body: '' });
  if (!res.ok) {
    const text = await res.text().catch(() => '');
    throw new Error(`Create folder failed (${res.status})${text ? `: ${text.slice(0, 200)}` : ''}`);
  }
}

export async function createFileS3(name: string, prefix = '', content = '', bucket = DEFAULT_BUCKET): Promise<void> {
  const cleanPrefix = normalizePrefix(prefix);
  const base = cleanPrefix ? (cleanPrefix.endsWith('/') ? cleanPrefix : `${cleanPrefix}/`) : '';
  const cleanName = name.trim().replace(/^[/]+/g, '');
  if (!cleanName || cleanName.endsWith('/')) throw new Error('File name is required');
  const key = `${base}${cleanName}`;
  const url = `${S3_BASE}/${encodeURIComponent(bucket)}/${encodeKey(key)}`;
  const res = await fetch(url, { method: 'PUT', body: content });
  if (!res.ok) {
    const text = await res.text().catch(() => '');
    throw new Error(`Create file failed (${res.status})${text ? `: ${text.slice(0, 200)}` : ''}`);
  }
}

export function downloadS3Url(key: string, bucket = DEFAULT_BUCKET): string {
  return `${S3_BASE}/${encodeURIComponent(bucket)}/${encodeKey(normalizePrefix(key))}`;
}

export function formatBytes(bytes?: number): string {
  if (bytes === undefined || bytes === null || Number.isNaN(bytes)) return '';
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.min(Math.floor(Math.log(bytes) / Math.log(k)), sizes.length - 1);
  return `${parseFloat((bytes / Math.pow(k, i)).toFixed(i === 0 ? 0 : 1))} ${sizes[i]}`;
}
