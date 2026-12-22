# ADR 0008 · Sesiones, celulares y PIN

Estado: propuesto (Puerta 2) · 2026-12-22

## Contexto

Celular y PIN de 6 cifras, sin SMS. RNF-07 bloquea la cuenta entera: un extraño deja fuera al dueño, y aun así caben 480 000 intentos diarios contra 1 000 números.

## Opciones para el bloqueo

1. Por número (RNF-07).
2. Por número y celular. Un atacante inventa celulares y nunca se bloquea.
3. **Celulares conocidos y desconocidos**, más un límite por conexión.

## Decisión

Opción 3.

- **PIN**: Argon2id con sal y con una clave del servidor que no está en la base. Sin ella, una base filtrada entrega los PIN en horas.
- **Celular conocido**: el que ya entró a esa cuenta. Contador propio: 5 fallos, 15 minutos.
- **Desconocidos**: un contador por número: 5 fallos, 15 minutos; 10 en un día, 24 horas. No afecta a los conocidos.
- **Por conexión**: 30 fallos por hora. Un número sin cuenta responde igual que uno con cuenta.
- El intento se cuenta antes de comprobar el PIN: veinte envíos simultáneos son veinte intentos. Los contadores viven en PostgreSQL.
- **Sesión**: token al azar; el servidor guarda su huella y el celular lo guarda en `expo-secure-store`. Cada pedido la consulta: un cierre remoto vale al instante.
- **Básico**: al entrar un celular nuevo se cierran las demás sesiones, bajo el candado de la bodega (ADR 0007).
- **Costos**: solo las rutas `/dueno/` los devuelven; el celular nunca los guarda.

## Consecuencias

- El dueño sigue entrando desde su celular durante un ataque. Con celular nuevo, necesita al administrador.
- Muchos clientes de un operador comparten conexión: por eso el límite cuenta solo fallos y es alto.
- Perder la clave del servidor obliga a restablecer todos los PIN.
- No comprobado: ver la conexión real del cliente depende del despliegue.
