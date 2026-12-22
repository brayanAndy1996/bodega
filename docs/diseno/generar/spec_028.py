"""Spec 028: imprimir las ventas en una tiquetera. Por revisar por el usuario."""
from kit import *
from aprobadas import hint
from spec_003 import circulo, fila, icono, SUAVE
from spec_006 import barra, dale, filas, listo, nota, saludo, suelto, sueltos, ver
from spec_009 import antes, arriba, cobraste, co01, cuando, hecho, papa, rojo_texto, ultima

# Los avisos de imprimir, iguales en «Venta lista» y en «Venta»
def no_salio(que,boton=''): return f'<div role="alert" style="padding: 12px 16px; border-radius: 16px; background: #fbe0d6; color: #94280f; font-size: 15px; line-height: 1.45"><strong style="display: block; font-weight: 600">No se pudo imprimir.</strong>{que} Tu venta ya está guardada.{f"""<a href="TiqueteraElegir.dc.html" style="margin-top: 10px; min-height: 48px; border-radius: 24px; background: #ffffff; color: #94280f; font-size: 16px; font-weight: 600; text-decoration: none; display: flex; align-items: center; justify-content: center">{boton}</a>""" if boton else ""}</div>'
salio=nota("Enviado a tu tiquetera. Si no salió, revisa el papel.","print")
giro=f'<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="{GRN}" stroke-width="2.6" stroke-linecap="round" aria-hidden="true" style="flex: none"><path d="M12 3a9 9 0 1 0 9 9"></path></svg>'
boton_imprimir=ghost("Imprimir","ListoE.dc.html","print")
imprimiendo=f'<button type="button" disabled aria-busy="true" style="min-height: 52px; border-radius: 26px; background: rgba(255,255,255,0.8); border: 1px solid #ffffff; color: {GRN}; opacity: 0.75; font: inherit; font-size: 16px; font-weight: 600; display: flex; align-items: center; justify-content: center; gap: 9px">{giro}Imprimiendo…</button>'

# 08e Venta lista: «Imprimir» sale solo si ya hay una tiquetera elegida
def abajo(b=boton_imprimir): return btn("Nueva venta","EscanearD.dc.html")+f'<div style="display: grid; grid-template-columns: 1fr 1fr; gap: 10px">{b}{ghost("Ir al inicio","InicioB.dc.html")}</div>'+rojo_texto("Anular venta","VentaPregunta.dc.html","margin: -2px 0 -10px")
pagado=filas(("4 productos","S/ 17.00"),("Pagó en efectivo","S/ 20.00"),("Hora","10:42 a. m."))
def lista(clave,aviso='',b=boton_imprimir): screen(clave,'Venta lista',listo+dale("S/ 3.00")+pagado+aviso,gap=14,over=foot(abajo(b)))
lista('ListoE'); lista('ListoImprimiendo',b=imprimiendo); lista('ListoEnviado',salio)
lista('ListoNoImprimio',no_salio("Revisa que la tiquetera esté prendida y cerca, y que otro celular no la esté usando."))
# El aviso con botón es más alto: el sello se achica, como en un celular bajo.
sello=f'<div style="display: flex; flex-direction: column; align-items: center; gap: 6px"><div style="width: 72px; height: 72px; border-radius: 50%; background: rgba(255,255,255,0.6); display: flex; align-items: center; justify-content: center"><div style="width: 52px; height: 52px; border-radius: 50%; background: {GB}; display: flex; align-items: center; justify-content: center">{ic("check",30,"#ffffff",2.8)}</div></div><h1 role="status" style="margin: 0; font-size: 28px; font-weight: 700">Venta registrada</h1></div>'
screen('ListoApagado','Venta lista',sello+dale("S/ 3.00")+no_salio("Prende el Bluetooth de tu celular.","Abrir el Bluetooth")+pagado,gap=14,over=foot(abajo()))

# 26b Venta: volver a imprimir una de antes
def venta(clave,cuerpo,pie): screen(clave,'Venta',arriba+cuerpo,gap=14,over=foot(pie))
venta('VentaImprimir',cuando("ayer, 6:40 p. m.")+cobraste("S/ 17.00")+co01,boton_imprimir+rojo_texto("Anular venta","VentaPregunta.dc.html","margin-bottom: -10px"))
venta('VentaImprimirAnulada',cuando("hoy, 10:40 a. m.")+antes+cobraste("S/ 2.30",True)+papa,boton_imprimir)
venta('VentaImprimirRecien',cuando("hoy, 10:40 a. m.")+hecho+cobraste("S/ 2.30",True)+papa,btn("Listo","Ventas.dc.html")+boton_imprimir)
venta('VentaImprimirPorEnviar',cuando("hoy, 10:42 a. m.")+cobraste("S/ 17.00")+co01,nota("Esta venta todavía no llegó a internet. La podrás anular cuando llegue. Si ya devolviste el dinero, acuérdate de anularla: la verás en «Ventas».","offline")+ghost("Ver ventas por enviar","PorEnviar.dc.html")+boton_imprimir)

# 18d Ajustes
guardados=f'<section style="{SUAVE}; border-radius: 24px; padding: 18px; display: flex; flex-direction: column; gap: 12px"><div style="display: flex; align-items: center; gap: 12px">{circulo("save")}<h2 style="margin: 0; font-size: 18px; line-height: 1.35; font-weight: 600">Tus datos están guardados en internet</h2></div>{hint("Si pierdes o cambias tu celular, entra con tu número y tu PIN.",INK)}</section>'
def ajustes(clave,detalle,destino): screen(clave,'Ajustes',f'''{top("Ajustes","InicioB.dc.html")}{guardados}
<div style="{CARD}; padding: 6px 12px">{fila(pic("tienda",44,30),"Bodega Rosita","Nombre de tu bodega")}{fila(icono("print"),"Tiquetera",detalle,True,destino)}{fila(icono("lock"),"Cambiar mi PIN","Te pedirá el PIN de ahora",True,"CambiarPin.dc.html")}{fila(icono("exit"),"Salir","Para volver necesitas tu celular y tu PIN",False,"MainB.dc.html")}</div>
<div style="padding: 0 6px">{hint("La app se abre sin pedir tu PIN. Ponle clave a la pantalla de tu celular.")}</div>''',gap=14)
ajustes('AjustesD',"Conecta una para imprimir tus ventas","TiqueteraElegir.dc.html")
ajustes('AjustesElegida',"Impresora 58 · papel angosto","Tiquetera.dc.html")

# 27 Tiquetera: elegir
cabeza=top("Tiquetera","AjustesD.dc.html")
def paso(n,t): return f'<li style="display: flex; align-items: flex-start; gap: 12px; font-size: 16px; line-height: 1.45"><span aria-hidden="true" style="width: 28px; height: 28px; flex: none; border-radius: 50%; background: {GB}; color: #ffffff; font-size: 15px; font-weight: 600; display: flex; align-items: center; justify-content: center">{n}</span><span style="padding-top: 2px">{t}</span></li>'
# Sin dibujo: el celular no siempre sabe cuál es una impresora y cuál un parlante
def aparato(nombre): return f'<a href="Tiquetera.dc.html" style="min-height: 60px; padding: 6px; display: flex; align-items: center; gap: 14px; color: {INK}; text-decoration: none"><strong style="flex: 1; font-size: 16px; font-weight: 600">{nombre}</strong>{ic("next",20,INK)}</a>'
pasos=f'<ol style="{CARD}; margin: 0; padding: 18px; list-style: none; display: flex; flex-direction: column; gap: 14px">{paso(1,"Prende tu tiquetera.")}{paso(2,"Conéctala en el Bluetooth de tu celular. Si pide una clave, prueba con 0000 o 1234.")}{paso(3,"Vuelve aquí y tócala en la lista.")}</ol>'
abrir=ghost("Abrir el Bluetooth","TiqueteraElegir.dc.html")
def elegir(clave,lo_de_abajo,con_boton=True): screen(clave,'Tiquetera',cabeza+pasos+(abrir if con_boton else '')+h2("¿Cuál es tu tiquetera?")+lo_de_abajo,gap=16)
def caja(texto,boton=''): return f'<div role="status" style="{CARD}; padding: 16px 18px; display: flex; flex-direction: column; gap: 14px"><p style="margin: 0; font-size: 16px; line-height: 1.5">{texto}</p>{boton}</div>'
fuerte=lambda t: btn(t,"TiqueteraElegir.dc.html",arrow=False)
elegir('TiqueteraElegir',f'<div style="{CARD}; padding: 6px 12px">{aparato("Impresora 58")}{aparato("Parlante de la sala")}</div>')
elegir('TiqueteraSinPermiso',caja("Para ver tu tiquetera, la app necesita un permiso. Tu celular lo llama «Dispositivos cercanos». No usa tu ubicación.",fuerte("Dar permiso")))
elegir('TiqueteraNegado',caja("Sin ese permiso no se puede imprimir. En los ajustes, toca «Permisos», «Dispositivos cercanos» y «Permitir».",fuerte("Abrir los ajustes")))
elegir('TiqueteraApagado',caja("El Bluetooth de tu celular está apagado.",fuerte("Abrir el Bluetooth")),con_boton=False)
elegir('TiqueteraNinguna',caja("Tu celular todavía no está conectado a ninguna tiquetera."))
screen('TiqueteraSinModulo','Tiquetera',f'{cabeza}<div style="padding: 60px 10px 0; display: flex; flex-direction: column; align-items: center; gap: 18px; text-align: center">{im("celular",150,"filter: drop-shadow(0 16px 16px rgba(60,50,30,0.2))")}<p role="status" style="margin: 0; font-size: 20px; line-height: 1.4; font-weight: 600">Esta app no puede imprimir.</p><p style="margin: 0; font-size: 16px; line-height: 1.5; color: {MUT}">Para usar tu tiquetera, instala «Mi Bodega» con su archivo. Lo demás funciona igual.</p></div>',gap=16,over=foot(btn("Volver","AjustesD.dc.html",arrow=False)))

# 27 Tiquetera: elegida
def papel(t,mm,on): return f'<button type="button" aria-pressed="{"true" if on else "false"}" style="min-height: 64px; border-radius: 18px; border: {"2px solid "+GRN if on else "1px solid #ffffff"}; background: {"#ffffff" if on else "rgba(255,255,255,0.7)"}; font: inherit; color: {INK}; display: flex; flex-direction: column; align-items: center; justify-content: center"><strong style="font-size: 16px; font-weight: 600">{t}</strong><span style="font-size: 14px; color: {MUT}">{mm}</span></button>'
llave=f'<span aria-hidden="true" style="width: 52px; height: 32px; flex: none; border-radius: 16px; background: #a9bdb5; position: relative"><span style="position: absolute; left: 3px; top: 3px; width: 26px; height: 26px; border-radius: 50%; background: #ffffff"></span></span>'
esta=f'<div style="{CARD}; padding: 12px 14px; display: flex; align-items: center; gap: 14px">{icono("print")}<span style="flex: 1"><strong style="display: block; font-size: 17px; font-weight: 600">Impresora 58</strong><span style="font-size: 14px; color: {MUT}">Tu tiquetera</span></span>{more("Cambiar","TiqueteraElegir.dc.html")}</div>'
ancho=h2("¿Qué ancho tiene el papel?")+f'<div style="display: grid; grid-template-columns: 1fr 1fr; gap: 10px">{papel("Angosto","58 mm",True)}{papel("Ancho","80 mm",False)}</div>'
siempre=f'<div role="switch" aria-checked="false" style="{CARD}; padding: 14px 16px; display: flex; align-items: center; gap: 14px"><span style="flex: 1"><strong style="display: block; font-size: 16px; font-weight: 600">Imprimir siempre al cobrar</strong><span style="display: block; font-size: 14px; line-height: 1.4; color: {MUT}">Si está apagado, tocas «Imprimir» cuando el cliente lo pida.</span></span>{llave}</div>'
leyenda=f'<div style="padding: 0 6px">{hint("Este papel no es boleta ni factura. Si te toca dar boleta, sigue dándola como hasta ahora.")}</div>'
prueba=btn("Imprimir una prueba","Tiquetera.dc.html",icon="print",arrow=False)
quitar=rojo_texto("Quitar la tiquetera","TiqueteraElegir.dc.html","margin-bottom: -10px")
screen('Tiquetera','Tiquetera',cabeza+esta+ancho+siempre+leyenda,gap=16,over=foot(prueba+quitar))
def numero(n,on=False): return f'<button type="button" aria-pressed="{"true" if on else "false"}" style="min-height: 64px; border-radius: 18px; border: {"2px solid "+GRN if on else "1px solid #ffffff"}; background: {"#ffffff" if on else "rgba(255,255,255,0.7)"}; font: inherit; font-size: 26px; font-weight: 700; color: {GRN if on else INK}">{n}</button>'
mira=f'<section style="{SUAVE}; border-radius: 22px; padding: 16px 18px; display: flex; flex-direction: column; gap: 12px"><h2 style="margin: 0; font-size: 18px; line-height: 1.35; font-weight: 600">Mira el papel. ¿Qué número se lee mejor?</h2><div style="display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px">{numero(1,True)}{numero(2)}{numero(3)}</div><p style="margin: 0; font-size: 15px; line-height: 1.45">Tiene que decir: <strong style="font-weight: 600">¿Compró maíz, piña y café?</strong></p>{hint("Si la raya salió partida en dos, tu papel es angosto. Si no salió nada, revisa que tenga papel; si tiene, puede que esa tiquetera no sirva con la app.")}</section>'
screen('TiqueteraPrueba','Tiquetera',cabeza+esta+mira+ancho,gap=14,over=foot(prueba+quitar))

# 02f Inicio: un papel que falló y nadie vio
perdido=f'<a href="VentaImprimir.dc.html" style="padding: 12px 14px 12px 16px; border-radius: 16px; background: rgba(21,51,43,0.08); box-sizing: border-box; color: {INK}; text-decoration: none; display: flex; align-items: center; gap: 12px; font-size: 15px; line-height: 1.45">{ic("print",24,MUT)}<span style="flex: 1">No salió el papel de la venta de S/&nbsp;17.00. Toca para verla.</span>{ic("next",20,INK)}</a>'
screen('InicioF','Inicio',f'''{saludo}{perdido}{search("Buscar por nombre o código")}{ultima}
{h2("Sin código de barras",f'<span style="font-size: 14px; color: {MUT}">Toca para agregar</span>')}
<div style="display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 16px 8px">{"".join(suelto(*p) for p in sueltos)}</div>''',gap=16,over=foot(ver,74)+barra("Inicio"))

# El papel, letra por letra: sale de contrato/papel.md, para que el dibujo no diga otra cosa
bloques=[b.split('\n')[:-1] for b in re.findall(r'```text\n(.*?)```',open(f'{ROOT}/../../specs/028-tiquetera/contrato/papel.md').read(),re.S)]
def renglon(r):
    texto,marca=r.rsplit('|',1)
    return f'<b>{texto}</b>' if 'negrita' in marca else texto
def hoja(clave,bloque,ancho,letra):
    dientes=", ".join(f"{100-i*2.5}% calc(100% - {0 if i%2 else 7}px)" for i in range(1,40))
    pre=f'<pre style="margin: 0; width: {ancho}px; box-sizing: border-box; padding: 26px 0 30px; background: #fffefa; color: #22211f; font: 500 {letra}px/1.5 \'DejaVu Sans Mono\', monospace; display: flex; flex-direction: column; align-items: center; box-shadow: 0 14px 30px rgba(40,50,40,0.22); clip-path: polygon(0 0, 100% 0, 100% calc(100% - 7px), {dientes}, 0 calc(100% - 7px))"><code style="font: inherit">{chr(10).join(map(renglon,bloque))}</code></pre>'
    open(f'{ROOT}/../fuente/{clave}.html','w').write(f'<!doctype html>\n<html lang="es"><head><meta charset="utf-8"><title>Papel de la tiquetera</title></head><body style="margin: 0"><div style="width: {W}px; height: {H}px; box-sizing: border-box; background: {BG}; display: flex; flex-direction: column; align-items: center; justify-content: center">{pre}</div></body></html>\n')
def papel_de(texto,n): return next(b for b in bloques if any(texto in r for r in b) and len(b[0].rsplit('|',1)[0])==n)
hoja('papel-de-venta',papel_de('Gaseosa',32),330,15.5)
hoja('papel-de-venta-80',papel_de('Gaseosa',48),370,12)
hoja('papel-de-venta-anulada',papel_de('ANULADA',32),330,15.5)
