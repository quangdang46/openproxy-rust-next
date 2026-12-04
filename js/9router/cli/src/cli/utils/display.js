const rustCliUtils = require("../../../../../../rust/cli-utils/index.cjs");

// Rust port: rust/cli-utils. The JS bodies are disabled; Rust errors propagate.

/**
 * Draw a box with border around content
 * @param {string} title - Box title
 * @param {string} content - Content to display inside box
 * @param {number} [width=60] - Box width
 */
function showBox(title, content, width = 60) {
  return rustCliUtils.showBox(title, content, width);
}

/**
 * Display a menu with numbered items
 * @param {string} title - Menu title
 * @param {string[]} items - Array of menu items
 * @param {string} [footer] - Optional footer text
 */
function showMenu(title, items, footer) {
  return rustCliUtils.showMenu(title, items, footer);
}

/**
 * Display data in table format
 * @param {string[]} headers - Array of column headers
 * @param {Array<Array<string|number>>} rows - Array of row data
 */
function showTable(headers, rows) {
  return rustCliUtils.showTable(headers, rows);
}

/**
 * Show colored status message
 * @param {string} message - Message to display
 * @param {string} [type="info"] - Status type: success, error, warning, info
 */
function showStatus(message, type = "info") {
  return rustCliUtils.showStatus(message, type);
}

/**
 * Clear the terminal screen
 */
function clearScreen() {
  console.clear();
}

/**
 * Show menu header with title and subtitle
 * @param {string} title - Main title
 * @param {string} subtitle - Optional subtitle
 */
function showHeader(title, subtitle) {
  return rustCliUtils.showHeader(title, subtitle);
}

module.exports = {
  showBox,
  showMenu,
  showTable,
  showStatus,
  clearScreen,
  showHeader
};
