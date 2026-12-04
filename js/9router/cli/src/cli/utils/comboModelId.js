const rustCliUtils = require("../../rust").loadRust("cli-utils");

// Rust port: rust/cli-utils. The JS body is disabled; Rust errors propagate.
function comboModelId(model) {
  return rustCliUtils.comboModelId(model);
}

module.exports = { comboModelId };
