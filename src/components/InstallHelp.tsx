import { needsIosInstall, useInstall } from '../lib/install';

export function InstallHelp() {
  const install = useInstall();
  if (needsIosInstall()) {
    return (
      <p className="banner">
        <strong>En iPhone, instálala antes de empezar:</strong> toca Compartir, luego «Agregar a inicio», y ábrela desde el ícono. Lo que registres aquí en Safari no pasa a la app instalada.
      </p>
    );
  }
  return install && <button type="button" className="btn ghost wide" onClick={install}>Instalar en este celular</button>;
}
