/**
 * Format bytes to human-readable size string
 * @param {number} bytes
 * @returns {string}
 */
export function formatSize(bytes) {
  if (!bytes) return "0 B";
  const units = ["B", "KB", "MB", "GB"];
  let size = bytes;
  let unitIndex = 0;
  while (size >= 1024 && unitIndex < units.length - 1) {
    size /= 1024;
    unitIndex++;
  }
  return `${size.toFixed(1)} ${units[unitIndex]}`;
}

/**
 * Format bytes per second to speed string
 * @param {number} bytesPerSecond
 * @returns {string}
 */
export function formatSpeed(bytesPerSecond) {
  return `${formatSize(bytesPerSecond)}/s`;
}

/**
 * Capitalize the first letter of a string
 * @param {string} name
 * @returns {string}
 */
export function capitalizeName(name) {
  if (!name) return name;
  return name.charAt(0).toUpperCase() + name.slice(1);
}

/**
 * Merge imported app data with existing app data.
 * Only overwrite fields where the imported value is non-empty and different from the existing value.
 * @param {Object} existingApp - The existing app data from the database
 * @param {Object} importedApp - The imported app data with new values
 * @returns {Object} - Merged app data
 */
export function mergeAppData(existingApp, importedApp) {
  const result = { ...existingApp };

  // String fields (non-nullable with defaults)
  const stringFields = ["version", "download_url", "category", "platform"];
  for (const field of stringFields) {
    if (importedApp[field] && importedApp[field] !== existingApp[field]) {
      result[field] = importedApp[field];
    }
  }

  // download_type (optional string)
  if (
    importedApp.download_type &&
    importedApp.download_type !== (existingApp.download_type || "exe")
  ) {
    result.download_type = importedApp.download_type;
  }

  // Nullable/optional string fields: only overwrite if not null and different
  const nullableFields = [
    "description",
    "icon_url",
    "author",
    "homepage_url",
    "file_hash",
    "silent_args",
    "download_dir",
    "install_dir",
  ];
  for (const field of nullableFields) {
    if (
      importedApp[field] != null &&
      importedApp[field] !== (existingApp[field] || "")
    ) {
      result[field] = importedApp[field];
    }
  }

  // file_size (nullable number)
  if (
    importedApp.file_size != null &&
    importedApp.file_size !== existingApp.file_size
  ) {
    result.file_size = importedApp.file_size;
  }

  return result;
}

/**
 * Strip common hash algorithm prefixes (sha256:, SHA1:, md5：, etc.) from a hash string.
 * @param {string|null|undefined} hash - The hash string with optional prefix
 * @returns {string|null} - The clean hash without prefix, or null if input was null
 */
export function stripHashPrefix(hash) {
  if (hash == null) return null;
  return (
    hash
      .replace(
        /^(?:sha256|sha1|sha512|sha384|md5|sha3[-_]?256|sha3[-_]?512|sha3[-_]?384|blake2b|blake2s)[:：]\s*/i,
        "",
      )
      .trim() || null
  );
}
