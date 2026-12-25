const BAD_FILE = 8;
const MISSING = 52;
let memory;
const view = () => new DataView(memory.buffer);
const none = () => MISSING;
const no_file = () => BAD_FILE;

export const attach = (from) => { memory = from; };

export function fd_write(file, parts, count, written) {
  const at = view();
  let text = "", sum = 0;
  for (let k = 0; k < count; k++) {
    const start = at.getUint32(parts + k * 8, true), size = at.getUint32(parts + k * 8 + 4, true);
    text += new TextDecoder().decode(new Uint8Array(memory.buffer, start, size));
    sum += size;
  }
  at.setUint32(written, sum, true);
  (file === 2 ? console.warn : console.log)(text);
  return 0;
}

export function environ_sizes_get(count, size) {
  view().setUint32(count, 0, true);
  view().setUint32(size, 0, true);
  return 0;
}

export function clock_time_get(id, _precision, to) {
  const ms = id === 0 ? Date.now() : performance.now();
  view().setBigUint64(to, BigInt(Math.round(ms * 1e6)), true);
  return 0;
}

export function random_get(to, size) {
  crypto.getRandomValues(new Uint8Array(memory.buffer, to, size));
  return 0;
}

export function proc_exit(code) {
  throw new Error(`The program ended itself with ${code}`);
}

export const environ_get = () => 0;
export const args_get = () => 0;
export const args_sizes_get = environ_sizes_get;
export const sched_yield = () => 0;
export { none as clock_res_get, none as poll_oneoff, none as path_open, none as path_filestat_get };
export { none as path_create_directory, none as path_remove_directory, none as path_unlink_file, none as path_rename };
export { none as path_readlink, none as path_symlink, none as path_link, none as path_filestat_set_times };
export { no_file as fd_close, no_file as fd_read, no_file as fd_seek, no_file as fd_fdstat_get, no_file as fd_tell };
export { no_file as fd_prestat_get, no_file as fd_prestat_dir_name, no_file as fd_filestat_get, no_file as fd_sync };
export { no_file as fd_fdstat_set_flags, no_file as fd_readdir, no_file as fd_pread, no_file as fd_pwrite };
export { no_file as fd_filestat_set_size, no_file as fd_datasync, no_file as fd_advise, no_file as fd_renumber };
