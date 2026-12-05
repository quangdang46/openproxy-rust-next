// Record-time shim: `node-machine-id@1.1.12` is a minified UMD bundle whose
// named ESM exports Node cannot detect (`import { machineIdSync }` fails).
// The 9router app loads it through bundlers that tolerate this; plain `node`
// record runs do not. Stub it deterministically — machineId only feeds
// provider request headers, never the recorded pure functions
// (`sizeToAspectRatio`, `isImageProvider`).
export async function resolve(specifier, context, next) {
  if (specifier === 'node-machine-id') {
    return {
      url: 'data:text/javascript,' + encodeURIComponent(
        'export const machineIdSync = () => "0123456789abcdef0123456789abcdef";' +
        'export const machineId = async () => "0123456789abcdef0123456789abcdef";' +
        'export default { machineIdSync, machineId };'
      ),
      shortCircuit: true,
    };
  }
  return next(specifier, context);
}
