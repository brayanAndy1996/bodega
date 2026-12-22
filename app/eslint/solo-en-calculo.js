// Regla `dinero/solo-en-calculo`: el dinero solo se opera dentro de src/calculo/.
const path = require('node:path');

const CARPETA_CALCULO = path.join(__dirname, '../src/calculo') + path.sep;
const MARCA = '__marcaCentimos';
const ARITMETICOS = new Set(['+', '-', '*', '/', '%', '**']);
const ASIGNACIONES = new Set(['+=', '-=', '*=', '/=', '%=', '**=']);

module.exports = {
  meta: {
    type: 'problem',
    docs: { description: 'El dinero solo se opera en src/calculo/' },
    schema: [],
    messages: {
      operar: 'El dinero solo se opera en app/src/calculo/. Crea ahí la función y llámala.',
      convertir: 'Solo app/src/calculo/ puede escribir «as Centimos». Usa centimos().',
    },
  },
  create(context) {
    if (path.resolve(context.filename).startsWith(CARPETA_CALCULO)) return {};

    const servicios = context.sourceCode.parserServices;
    if (!servicios?.program) {
      throw new Error('dinero/solo-en-calculo necesita el análisis con tipos (projectService)');
    }
    const comprobador = servicios.program.getTypeChecker();

    function esCentimos(tipo) {
      const base = comprobador.getBaseConstraintOfType(tipo) ?? tipo;
      if (base.isUnion()) return base.types.some(esCentimos);
      return base.getProperty(MARCA) !== undefined;
    }

    const esDinero = (nodo) => esCentimos(servicios.getTypeAtLocation(nodo));

    function revisarConversion(nodo) {
      if (esCentimos(servicios.getTypeFromTypeNode(nodo.typeAnnotation))) {
        context.report({ node: nodo, messageId: 'convertir' });
      }
    }

    function revisar(nodo, operandos) {
      if (operandos.some(esDinero)) context.report({ node: nodo, messageId: 'operar' });
    }

    return {
      BinaryExpression(nodo) {
        if (ARITMETICOS.has(nodo.operator)) revisar(nodo, [nodo.left, nodo.right]);
      },
      AssignmentExpression(nodo) {
        if (ASIGNACIONES.has(nodo.operator)) revisar(nodo, [nodo.left, nodo.right]);
      },
      UpdateExpression(nodo) {
        revisar(nodo, [nodo.argument]);
      },
      UnaryExpression(nodo) {
        if (nodo.operator === '+' || nodo.operator === '-') revisar(nodo, [nodo.argument]);
      },
      "CallExpression[callee.object.name='Math']"(nodo) {
        const conDinero = nodo.arguments.some((argumento) => {
          if (argumento.type !== 'SpreadElement') return esDinero(argumento);
          const lista = servicios.getTypeAtLocation(argumento.argument);
          const elemento = comprobador.getIndexTypeOfType(lista, 1 /* IndexKind.Number */);
          return elemento !== undefined && esCentimos(elemento);
        });
        if (conDinero) context.report({ node: nodo, messageId: 'operar' });
      },
      TSAsExpression: revisarConversion,
      TSTypeAssertion: revisarConversion,
    };
  },
};
