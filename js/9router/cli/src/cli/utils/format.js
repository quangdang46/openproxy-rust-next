const rustCliUtils = require("../../../../../../rust/cli-utils/index.cjs");

// Rust port: rust/cli-utils. The JS bodies are disabled; Rust errors propagate.
function truncate(text, maxLength) {
  return rustCliUtils.truncate(text, maxLength);
}

/**
 * Mask API key showing only first and last characters
 * @param {string} key - API key to mask
 * @returns {string} Masked key
 */
function maskKey(key) {
  return rustCliUtils.maskKey(key);
}

/**
 * Format date to readable string
 * @param {Date|string|number} date - Date to format
 * @returns {string} Formatted date string
 */
function formatDate(date) {
  return rustCliUtils.formatDate(date);
}

/**
 * Format number with commas
 * @param {number} num - Number to format
 * @returns {string} Formatted number
 */
function formatNumber(num) {
  return rustCliUtils.formatNumber(num);
}

/**
 * Format bytes to human readable size
 * @param {number} bytes - Bytes to format
 * @returns {string} Formatted size string
 */
function formatBytes(bytes) {
  return rustCliUtils.formatBytes(bytes);
}

/**
 * Get relative time string
 * @param {Date|string|number} date - Date to compare
 * @returns {string} Relative time string
 */
function getRelativeTime(date) {
  return rustCliUtils.getRelativeTime(date);
}

module.exports = {
  truncate,
  maskKey,
  formatDate,
  formatNumber,
  formatBytes,
  getRelativeTime
};
