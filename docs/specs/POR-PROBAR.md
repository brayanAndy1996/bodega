# Por probar en un celular real

Lo que ninguna máquina comprueba. El usuario lo prueba cuando quiere; nada espera por esto. Al probarlo se anota la fecha y qué pasó.

| Spec | Qué probar | Pasos | Resultado |
| --- | --- | --- | --- |
| 001 | La app se conecta con el servidor | README, sección «Cómo empezar». Debe decir «Conectado» | |
| 001 | La app avisa si no hay servidor | Con la app abierta: `docker compose -f infra/docker-compose.yml stop servidor` y tocar «Probar de nuevo». Debe decir «Sin conexión con el servidor» | |
