const { platform, arch } = process

const candidates = [
  './maplestory-api.node',
  `./maplestory-api.${platform}-${arch}-msvc.node`,
  `./maplestory-api.${platform}-${arch}-gnu.node`,
  `./maplestory-api.${platform}-${arch}-musl.node`,
  `./maplestory-api.${platform}-${arch}.node`,
  `@maplestory-api/binding-${platform}-${arch}`,
  './index.node',
]

let nativeBinding = null
let lastError = null

for (const candidate of candidates) {
  try {
    nativeBinding = require(candidate)
    break
  } catch (err) {
    lastError = err
  }
}

if (!nativeBinding) {
  throw new Error(
    `Failed to load native binding for ${platform}-${arch}: ${lastError}`
  )
}

module.exports = nativeBinding
