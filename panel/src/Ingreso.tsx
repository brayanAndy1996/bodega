// Pantallas 39.
import { useEffect, useRef, useState, type FormEvent } from 'react';

import tienda from '../../docs/diseno/iconos/tienda.webp';
import { AvisoMal, enfocar, Principal, SinConexion } from './piezas';
import { entrar, type Fallo } from './sesion';

export function Ingreso({ aviso }: { aviso?: string }) {
  const [usuario, setUsuario] = useState('');
  const [clave, setClave] = useState('');
  const [codigo, setCodigo] = useState('');
  const [enviando, setEnviando] = useState(false);
  const [fallo, setFallo] = useState<Fallo | null>(null);
  /** Con un 429: hasta cuándo hay que esperar. */
  const [espera, setEspera] = useState<{ hasta: number; ahora: number } | null>(null);
  const casillaCodigo = useRef<HTMLInputElement>(null);

  const hasta = espera?.hasta;
  useEffect(() => {
    if (hasta === undefined) return;
    // La hora, y no una cuenta de avisos: así sigue bien después de suspender la computadora.
    const reloj = setInterval(() => {
      const ahora = Date.now();
      if (ahora < hasta) return setEspera({ hasta, ahora });
      setEspera(null);
      setFallo(null);
    }, 250);
    return () => clearInterval(reloj);
  }, [hasta]);

  async function enviar(evento: FormEvent) {
    evento.preventDefault();
    if (enviando || espera) return;
    setEnviando(true);
    setFallo(null);
    const nuevo = await entrar({ usuario, clave, codigo });
    setEnviando(false);
    // Si entró, esta pantalla ya no está.
    if (!nuevo) return;
    // Sin respuesta, ese código quizá ya se usó.
    setCodigo('');
    setFallo(nuevo);
    if (nuevo.estado === 'rechazado' && nuevo.esperaSegundos) {
      const ahora = Date.now();
      setEspera({ hasta: ahora + nuevo.esperaSegundos * 1000, ahora });
    }
  }

  const sinConexion = fallo?.estado === 'sin_conexion';
  const mensaje = fallo ? fallo.estado === 'rechazado' && fallo.mensaje : aviso;

  return (
    <main className="pagina ingreso">
      <header className="marca">
        <img src={tienda} alt="" width="96" height="96" />
        <h1 ref={enfocar} tabIndex={-1}>
          Panel de Mi Bodega
        </h1>
      </header>
      <form onSubmit={(evento) => void enviar(evento)}>
        <label className="campo">
          <span>Usuario</span>
          <input
            type="text"
            autoComplete="username"
            autoCapitalize="none"
            spellCheck={false}
            required
            value={usuario}
            onChange={(e) => setUsuario(e.target.value)}
          />
        </label>
        <label className="campo">
          <span>Contraseña</span>
          <input
            type="password"
            autoComplete="current-password"
            required
            value={clave}
            onChange={(e) => setClave(e.target.value)}
          />
        </label>
        <div className="grupo">
          <label className="campo">
            <span>Código de 6 números</span>
            <input
              ref={casillaCodigo}
              type="text"
              inputMode="numeric"
              autoComplete="one-time-code"
              aria-describedby="donde-esta"
              required
              value={codigo}
              onChange={(e) => {
                setCodigo(e.target.value);
                if (sinConexion) setFallo(null);
              }}
            />
          </label>
          <p id="donde-esta" className="nota">
            Está en la app de códigos de tu celular.
          </p>
        </div>
        {mensaje && (
          <AvisoMal mensaje={mensaje} espera={espera ? espera.hasta - espera.ahora : undefined} />
        )}
        {sinConexion ? (
          <SinConexion
            alProbar={() => {
              setFallo(null);
              casillaCodigo.current?.focus();
            }}
          />
        ) : (
          <Principal type="submit" disabled={enviando || espera !== null}>
            {enviando ? 'Entrando…' : 'Entrar'}
          </Principal>
        )}
      </form>
      <p className="tarjeta ayuda nota">
        ¿Perdiste la contraseña o tu app de códigos? Se crean otras desde la computadora del
        servidor. El README dice cómo.
      </p>
    </main>
  );
}
