const path = require('node:path');
const { getDefaultConfig } = require('expo/metro-config');

const config = getDefaultConfig(__dirname);
// tokens.json se importa desde docs/diseno/, que está fuera de la app.
config.watchFolders = [...(config.watchFolders ?? []), path.resolve(__dirname, '../docs/diseno')];
// La versión web de expo-sqlite y del lector de códigos trae archivos wasm.
config.resolver.assetExts.push('wasm');

module.exports = config;
