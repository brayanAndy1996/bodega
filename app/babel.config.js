// Lo de siempre de Expo. Solo en las pruebas: Jest no entiende `import()`, y esta marca hace que
// Babel lo cambie por `require`, como hace @babel/plugin-transform-dynamic-import.
const convertirImport = () => ({
  pre() {
    this.file.set('@babel/plugin-proposal-dynamic-import', '7.0.0');
  },
});

module.exports = (api) => {
  const enPruebas = api.env('test');
  return { presets: ['babel-preset-expo'], plugins: enPruebas ? [convertirImport] : [] };
};
