type ZipEntry = {
  name: string;
  data: Uint8Array;
  lastModified?: Date;
};

// CRC32 (IEEE)
const crcTable = (() => {
  const table = new Uint32Array(256);
  for (let i = 0; i < 256; i++) {
    let c = i;
    for (let k = 0; k < 8; k++) {
      c = (c & 1) ? (0xedb88320 ^ (c >>> 1)) : (c >>> 1);
    }
    table[i] = c >>> 0;
  }
  return table;
})();

function crc32(buf: Uint8Array): number {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    c = crcTable[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  }
  return (c ^ 0xffffffff) >>> 0;
}

function dosDateTime(date = new Date()): { time: number; date: number } {
  const year = Math.max(1980, date.getFullYear());
  const month = date.getMonth() + 1;
  const day = date.getDate();
  const hours = date.getHours();
  const minutes = date.getMinutes();
  const seconds = Math.floor(date.getSeconds() / 2);
  const dosTime = (hours << 11) | (minutes << 5) | seconds;
  const dosDate = ((year - 1980) << 9) | (month << 5) | day;
  return { time: dosTime, date: dosDate };
}

function u16(n: number): number[] { return [n & 0xff, (n >>> 8) & 0xff]; }
function u32(n: number): number[] { return [n & 0xff, (n >>> 8) & 0xff, (n >>> 16) & 0xff, (n >>> 24) & 0xff]; }

function strBytes(s: string): Uint8Array {
  return new TextEncoder().encode(s);
}

function concat(chunks: Uint8Array[]): Uint8Array {
  const total = chunks.reduce((sum, c) => sum + c.length, 0);
  const out = new Uint8Array(total);
  let offset = 0;
  for (const c of chunks) {
    out.set(c, offset);
    offset += c.length;
  }
  return out;
}

export function makeZip(files: ZipEntry[]): Blob {
  const localParts: Uint8Array[] = [];
  const centralParts: Uint8Array[] = [];
  let offset = 0;

  for (const file of files) {
    const nameBytes = strBytes(file.name);
    const data = file.data;
    const crc = crc32(data);
    const { time, date } = dosDateTime(file.lastModified);
    const flags = 0x0800; // UTF-8 filenames
    const method = 0; // store
    const size = data.length;

    // Local file header
    const local = new Uint8Array([
      0x50, 0x4b, 0x03, 0x04, // signature
      20, 0,                  // version needed
      ...u16(flags),
      ...u16(method),
      ...u16(time),
      ...u16(date),
      ...u32(crc),
      ...u32(size),           // compressed size
      ...u32(size),           // uncompressed size
      ...u16(nameBytes.length),
      ...u16(0),              // extra len
    ]);
    localParts.push(local, nameBytes, data);

    // Central directory header
    const central = new Uint8Array([
      0x50, 0x4b, 0x01, 0x02, // signature
      20, 0,                  // version made by
      20, 0,                  // version needed
      ...u16(flags),
      ...u16(method),
      ...u16(time),
      ...u16(date),
      ...u32(crc),
      ...u32(size),
      ...u32(size),
      ...u16(nameBytes.length),
      ...u16(0), // extra
      ...u16(0), // comment
      ...u16(0), // disk start
      ...u16(0), // internal attrs
      ...u32(0), // external attrs
      ...u32(offset),
    ]);
    centralParts.push(central, nameBytes);

    offset += local.length + nameBytes.length + data.length;
  }

  const centralBlob = concat(centralParts);
  const eocd = new Uint8Array([
    0x50, 0x4b, 0x05, 0x06, // signature
    ...u16(0), // disk no
    ...u16(0), // disk start
    ...u16(files.length),
    ...u16(files.length),
    ...u32(centralBlob.length),
    ...u32(offset),
    ...u16(0), // comment len
  ]);

  return new Blob([...localParts, centralBlob, eocd], { type: 'application/zip' });
}
