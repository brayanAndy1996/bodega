"""Spec 028: imprimir las ventas en una tiquetera. Borrador, por revisar por el usuario."""
from kit import *
from aprobadas import hint
from spec_003 import circulo, fila, icono, SUAVE
from spec_006 import dale, filas, listo
from spec_009 import arriba, cobraste, co01, cuando, rojo_texto

# 08e Venta lista: «Imprimir» sale solo si ya hay una tiquetera elegida
def abajo(imprimir): return btn("Nueva venta","EscanearD.dc.html")+f'<div style="display: grid; grid-template-columns: 1fr 1fr; gap: 10px">{ghost(imprimir,"ListoE.dc.html","print")}{ghost("Ir al inicio","InicioB.dc.html")}</div>'+rojo_texto("Anular venta","VentaPregunta.dc.html","margin: -2px 0 -10px")
pagado=filas(("10 productos","S/ 17.00"),("Pagó en efectivo","S/ 20.00"),("Hora","10:42 a. m."))
screen('ListoE','Venta lista',listo+dale("S/ 3.00")+pagado,gap=16,over=foot(abajo("Imprimir")))
fallo=f'<div role="alert" style="padding: 12px 16px; border-radius: 16px; background: #fbe0d6; color: #94280f; font-size: 15px; line-height: 1.45"><strong style="display: block; font-weight: 600">No se pudo imprimir.</strong>Revisa que la tiquetera esté prendida, cerca y con papel. Tu venta ya está guardada.</div>'
screen('ListoNoImprimio','Venta lista',listo+dale("S/ 3.00")+pagado+fallo,gap=14,over=foot(abajo("Imprimir")))

# 26b Venta: volver a imprimir una de antes
screen('VentaImprimir','Venta',arriba+cuando("ayer, 6:40 p. m.")+cobraste("S/ 17.00")+co01,gap=14,over=foot(ghost("Imprimir","VentaImprimir.dc.html","print")+rojo_texto("Anular venta","VentaPregunta.dc.html","margin-bottom: -10px")))

# 18d Ajustes
guardados=f'<section style="{SUAVE}; border-radius: 24px; padding: 18px; display: flex; flex-direction: column; gap: 12px"><div style="display: flex; align-items: center; gap: 12px">{circulo("save")}<h2 style="margin: 0; font-size: 18px; line-height: 1.35; font-weight: 600">Tus datos están guardados en internet</h2></div>{hint("Si pierdes o cambias tu celular, entra con tu número y tu PIN.",INK)}</section>'
screen('AjustesD','Ajustes',f'''{top("Ajustes","InicioB.dc.html")}{guardados}
<div style="{CARD}; padding: 6px 12px">{fila(pic("tienda",44,30),"Bodega Rosita","Nombre de tu bodega")}{fila(icono("print"),"Tiquetera","Conecta una para imprimir tus ventas",True,"TiqueteraElegir.dc.html")}{fila(icono("lock"),"Cambiar mi PIN","Te pedirá el PIN de ahora",True,"CambiarPin.dc.html")}{fila(icono("exit"),"Salir","Para volver necesitas tu celular y tu PIN",False,"MainB.dc.html")}</div>
<div style="padding: 0 6px">{hint("La app se abre sin pedir tu PIN. Ponle clave a la pantalla de tu celular.")}</div>''',gap=14)

# 27 Tiquetera
cabeza=top("Tiquetera","AjustesD.dc.html")
def paso(n,t): return f'<li style="display: flex; align-items: flex-start; gap: 12px; font-size: 16px; line-height: 1.45"><span aria-hidden="true" style="width: 28px; height: 28px; flex: none; border-radius: 50%; background: {GB}; color: #ffffff; font-size: 15px; font-weight: 600; display: flex; align-items: center; justify-content: center">{n}</span><span style="padding-top: 2px">{t}</span></li>'
# Sin dibujo: el celular no siempre sabe cuál es una impresora y cuál un parlante
def aparato(nombre): return f'<a href="Tiquetera.dc.html" style="min-height: 60px; padding: 6px; display: flex; align-items: center; gap: 14px; color: {INK}; text-decoration: none"><strong style="flex: 1; font-size: 16px; font-weight: 600">{nombre}</strong>{ic("next",20,INK)}</a>'
screen('TiqueteraElegir','Tiquetera',f'''{cabeza}
<ol style="{CARD}; margin: 0; padding: 18px; list-style: none; display: flex; flex-direction: column; gap: 14px">{paso(1,"Prende tu tiquetera.")}{paso(2,"Conéctala en el Bluetooth de tu celular. Si pide una clave, prueba con 0000 o 1234.")}{paso(3,"Vuelve aquí y tócala en la lista.")}</ol>
{ghost("Abrir el Bluetooth","TiqueteraElegir.dc.html")}
{h2("¿Cuál es tu tiquetera?")}
<div style="{CARD}; padding: 6px 12px">{aparato("Impresora 58")}{aparato("Parlante de la sala")}</div>''',gap=16)
def papel(t,mm,on): return f'<button type="button" aria-pressed="{"true" if on else "false"}" style="min-height: 64px; border-radius: 18px; border: {"2px solid "+GRN if on else "1px solid #ffffff"}; background: {"#ffffff" if on else "rgba(255,255,255,0.7)"}; font: inherit; color: {INK}; display: flex; flex-direction: column; align-items: center; justify-content: center"><strong style="font-size: 16px; font-weight: 600">{t}</strong><span style="font-size: 14px; color: {MUT}">{mm}</span></button>'
llave=f'<span aria-hidden="true" style="width: 52px; height: 32px; flex: none; border-radius: 16px; background: #a9bdb5; position: relative"><span style="position: absolute; left: 3px; top: 3px; width: 26px; height: 26px; border-radius: 50%; background: #ffffff"></span></span>'
screen('Tiquetera','Tiquetera',f'''{cabeza}
<div style="{CARD}; padding: 12px 14px; display: flex; align-items: center; gap: 14px">{icono("print")}<span style="flex: 1"><strong style="display: block; font-size: 17px; font-weight: 600">Impresora 58</strong><span style="font-size: 14px; color: {MUT}">Tu tiquetera</span></span>{more("Cambiar","TiqueteraElegir.dc.html")}</div>
{h2("¿Qué ancho tiene el papel?")}
<div style="display: grid; grid-template-columns: 1fr 1fr; gap: 10px">{papel("Angosto","58 mm",True)}{papel("Ancho","80 mm",False)}</div>
<div role="switch" aria-checked="false" style="{CARD}; padding: 14px 16px; display: flex; align-items: center; gap: 14px"><span style="flex: 1"><strong style="display: block; font-size: 16px; font-weight: 600">Imprimir siempre al cobrar</strong><span style="display: block; font-size: 14px; line-height: 1.4; color: {MUT}">Si está apagado, tocas «Imprimir» cuando el cliente lo pida.</span></span>{llave}</div>
<div style="padding: 0 6px">{hint("Este papel no es boleta ni factura. Si te toca dar boleta, sigue dándola como hasta ahora.")}</div>''',gap=16,over=foot(btn("Imprimir una prueba","Tiquetera.dc.html",icon="print",arrow=False)+rojo_texto("Quitar la tiquetera","TiqueteraElegir.dc.html","margin-bottom: -10px")))

# El papel, letra por letra: 32 por renglón en 58 mm, 48 en 80 mm
def renglones(n):
    d=lambda a,b: a[:n-len(b)-1].ljust(n-len(b))+b
    c=lambda t: t.center(n).rstrip()
    raya='-'*n
    return ['<b>'+c('BODEGA ROSITA')+'</b>',c('22/12/2026   10:42 a. m.'),raya,
        d('1 x Leche Gloria 400 g','4.50'),d('3 x Gaseosa 500 ml','9.00'),d('5 x Pan francés','1.50'),d('0.571 kg x Papa amarilla','2.00'),raya,
        '<b>'+d('TOTAL','S/ 17.00')+'</b>',d('Pagó en efectivo','20.00'),d('Vuelto','3.00'),raya,c('¡Gracias por su compra!'),'',c('No es boleta ni factura.')]
def hoja(n,ancho,letra): return f'<pre style="margin: 0; width: {ancho}px; box-sizing: border-box; padding: 26px 0 30px; background: #fffefa; color: #22211f; font: 500 {letra}px/1.5 \'DejaVu Sans Mono\', monospace; display: flex; flex-direction: column; align-items: center; box-shadow: 0 14px 30px rgba(40,50,40,0.22); clip-path: polygon(0 0, 100% 0, 100% calc(100% - 7px), {", ".join(f"{100-i*2.5}% calc(100% - {0 if i%2 else 7}px)" for i in range(1,40))}, 0 calc(100% - 7px))"><code style="font: inherit">{chr(10).join(renglones(n))}</code></pre>'
open(f'{ROOT}/../fuente/papel-de-venta.html','w').write(f'<!doctype html>\n<html lang="es"><head><meta charset="utf-8"><title>Papel de la tiquetera</title></head><body style="margin: 0"><div style="width: {W}px; height: {H}px; box-sizing: border-box; background: {BG}; display: flex; flex-direction: column; align-items: center; justify-content: center">{hoja(32,330,15.5)}</div></body></html>\n')
