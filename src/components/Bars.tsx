import { useMemo } from 'react';
import { barRuns, encodeBars } from '../lib/bars';

export function Bars({ code }: { code: string }) {
  const { runs, width } = useMemo(() => {
    const bits = encodeBars(code);
    return { runs: barRuns(bits), width: bits.length };
  }, [code]);
  return (
    <figure className="bars">
      <svg viewBox={`-11 0 ${width + 22} 40`} preserveAspectRatio="none" shapeRendering="crispEdges" role="img" aria-label={`Código de barras ${code}`}>
        {runs.map(([x, w]) => <rect key={x} x={x} width={w} height="40" />)}
      </svg>
      <figcaption>{code}</figcaption>
    </figure>
  );
}
