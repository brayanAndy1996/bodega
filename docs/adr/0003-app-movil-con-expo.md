# ADR 0003 · App móvil con Expo

Estado: aceptado (Puerta 2) · 2026-12-22

## Contexto

Android primero, iPhone después. Escáner rápido en celulares de 3 GB (RNF-01) y una cola que no pierda ventas (RNF-04). El usuario debe ver avances en su celular.

## Opciones

1. **Expo** (React Native, TypeScript).
2. **Flutter** (Dart).
3. **Web instalable** (PWA).

## Decisión

Expo, SDK 58, con TypeScript estricto, `expo-router`, `expo-sqlite`, `expo-camera` y `expo-secure-store`.

Criterios de fábrica:

| Criterio | Expo | Flutter | Web |
| --- | --- | --- | --- |
| Tipos estrictos | Sí | Sí | Sí |
| Popular entre los modelos | Mucho | Bastante | Mucho |
| Cliente generado desde OpenAPI | Probado | Menos usado | Probado |
| Lenguajes del repositorio | 2 | 3 | 2 |
| Lint extensible | ESLint | Sí | ESLint |
| Escáner y guardado nativos | Sí | Sí | No |

## Consecuencias

- La app y el panel comparten lenguaje, cliente generado y reglas de lint.
- La web instalable se descarta: el navegador puede borrar sus datos y el escáner depende de cada navegador. Es un supuesto razonable, no lo medí.
- Flutter se descarta por sumar un tercer lenguaje y un generador de cliente menos usado.
- Riesgo: el SDK 58 es posterior a lo que conozco. Solo está comprobado que los paquetes existen y, por el orquestador, que `expo-camera` lee los códigos necesarios. La spec 002 debe confirmar en un celular real: tiempo de escaneo, Expo Go y durabilidad de SQLite ante apagones.
- Expo publica varias versiones al año; hay que seguirlas.
- No se usan módulos nativos propios, para conservar Expo Go. **Una excepción**: la tiquetera (ADR 0011). La app sigue abriendo en Expo Go, sin imprimir.
