"""Spec 020: el panel del administrador, una página web. Por revisar por el usuario. Textos: «Pantallas y textos» de `valores.md`. Todo es inventado: las bodegas, los celulares 900 000 00x y el usuario «ejemplo»."""
from kit import *
from aprobadas import field, hint
from spec_003 import aviso
from spec_005 import verde
from spec_007 import apagado
from spec_009 import vacio
from spec_014 import AMB, AMB_SUAVE
from spec_017 import pila

# Una columna de 560 como máximo; la página se desliza entera
def pagina(clave,titulo,dentro,tam=(W,H),gap=14,sube=0,over=''):
    screen(clave,titulo,f'<div style="width: 100%; max-width: 560px; margin: {f"-{sube}px" if sube else "0"} auto 0; display: flex; flex-direction: column; gap: {gap}px">{dentro}</div>',tam=tam,over=over)
titulo=lambda t: f'<h1 style="margin: 0; font-size: 26px; line-height: 1.25; font-weight: 700">{t}</h1>'
clara=lambda t,href,icono=None,st='': ghost(t,href,icono,'min-height: 48px; padding: 4px 18px; border-radius: 24px; '+st)

# 39 Ingreso al panel
def ingreso(clave,usuario='',clave_='',aviso_='',espera=False,tam=(W,H)):
    entrar=btn("Entrar","PanelBodegas.dc.html")
    casillas=field("Usuario",usuario)+field("Contraseña",clave_).replace('type="text"','type="password"')+pila(field("Código de 6 números","").replace('type="text"','type="text" inputmode="numeric" autocomplete="one-time-code"'),hint("Está en la app de códigos de tu celular."))
    ayuda=f'<div style="{CARD}; padding: 14px 16px">{hint("¿Perdiste la contraseña o tu app de códigos? Se crean otras desde la computadora del servidor. El README dice cómo.")}</div>'
    pagina(clave,'Panel de Mi Bodega',f'<div style="padding: 10px 0 4px; display: flex; flex-direction: column; align-items: center; gap: 10px; text-align: center">{im("tienda",96,"filter: drop-shadow(0 12px 12px rgba(60,50,30,0.18))")}{titulo("Panel de Mi Bodega")}</div>{casillas}{aviso_}{apagado(entrar) if espera else entrar}{ayuda}',tam=tam,gap=16)
mal=lambda t: aviso(t).replace('font-weight: 500','line-height: 1.45; font-weight: 500')
ingreso('PanelIngreso')
ingreso('PanelIngresoAncho',tam=ANCHO)
ingreso('PanelIngresoErrado','ejemplo','········',mal("El usuario, la contraseña o el código no son correctos. Cada código sirve una sola vez: espera el siguiente."))
ingreso('PanelIngresoEspera','ejemplo','········',mal('El código se escribió mal varias veces. Si no fuiste tú, alguien sabe tu contraseña: crea otra desde el servidor.<strong style="display: block; margin-top: 6px; font-weight: 600">Prueba otra vez en 15 minutos.</strong>'),True)

# 40 Bodegas, vistas el 28 de diciembre de 2026. La etiqueta va debajo del nombre: uno largo no la aplasta
COLORES={"En prueba":("#dfe3f3","#34406f"),"Activa":("#d6eee4","#0a5a41"),"En gracia":(AMB_SUAVE,AMB),"Solo ver":("#fbe0d6","#94280f")}
def estado(e,frase): return f'<span style="display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; font-size: 14px"><span style="padding: 3px 10px; border-radius: 13px; background: {COLORES[e][0]}; color: {COLORES[e][1]}; font-weight: 600; white-space: nowrap">{e}</span><span style="white-space: nowrap">{frase}</span></span>'
def bodega(nombre,celular,plan,e,frase): return f'<a href="PanelBodega.dc.html" style="{CARD}; padding: 12px 10px 12px 16px; display: flex; align-items: center; gap: 6px; color: {INK}; text-decoration: none"><span style="flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 3px"><strong style="font-size: 16px; line-height: 1.35; font-weight: 600">{nombre}</strong><span style="font-size: 14px; color: {MUT}">{celular} · {plan}</span>{estado(e,frase)}</span>{ic("next",20,MUT)}</a>'
LARGO="Bodega y Librería Santa Rosa de la Unión"
assert len(LARGO)==40
NANDU=bodega("Bodega Ñandú","900 000 002","Negocio","En gracia","Venció el 24/12/2026")
LARGA=bodega(LARGO,"900 000 003","Negocio","En gracia","Venció el 27/12/2026")
SOL=bodega("Minimarket El Sol","900 000 004","Básico","Activa","Pagado hasta el 30/12/2026")
CARMEN=bodega("Bodega Doña Carmen","900 000 005","Negocio","En prueba","Prueba hasta el 02/01/2027")
cabeza=f'<header style="display: flex; align-items: center; justify-content: space-between; gap: 12px">{titulo("Bodegas")}{clara("Salir","PanelIngreso.dc.html","exit")}</header>'
antes=hint("Tu ingreso anterior: 26/12/2026, 21:40. Si no fuiste tú, crea otra contraseña desde el servidor.")
def filtros(on): return '<div style="display: flex; gap: 8px">'+''.join(f'<button type="button" aria-pressed="{"true" if i==on else "false"}" style="min-height: 48px; padding: 0 16px; border-radius: 24px; border: 1px solid #ffffff; background: {GB if i==on else "rgba(255,255,255,0.78)"}; color: {"#ffffff" if i==on else INK}; font: inherit; font-size: 14px; font-weight: 600; white-space: nowrap">{t}</button>' for i,t in enumerate(["Por vencer","Solo ver","Todas"]))+'</div>'
buscar=search("Busca por nombre o celular")
def bodegas(clave,lista,on=0,texto='',**k): pagina(clave,'Bodegas',cabeza+antes+(buscar.replace('placeholder=',f'value="{texto}" placeholder=') if texto else buscar)+filtros(on)+lista,gap=12,**k)
bodegas('PanelBodegas',NANDU+LARGA+SOL+CARMEN)
bodegas('PanelBodegasAncho',NANDU+LARGA+SOL+CARMEN,tam=ANCHO)
bodegas('PanelBodegasChico',LARGA+SOL+CARMEN,tam=CHICO)
bodegas('PanelBodegasNada',vacio("tienda","No encontramos ninguna con «rosalinda».").replace('padding: 60px','padding: 40px'),2,"rosalinda")
bodegas('PanelBodegasSinConexion',f'<div role="alert" style="{CARD}; margin-top: 4px; padding: 26px 20px 20px; display: flex; flex-direction: column; align-items: center; gap: 16px; text-align: center"><span style="width: 74px; height: 74px; border-radius: 50%; background: #fbe0d6; display: flex; align-items: center; justify-content: center">{ic("offline",36,RED)}</span><p style="margin: 0; font-size: 17px; line-height: 1.45; font-weight: 500">No hay conexión con el servidor. Revisa tu internet y prueba de nuevo.</p>{btn("Probar de nuevo","PanelBodegas.dc.html",st="align-self: stretch")}</div>')

# 41 Bodega. Bodega Rosita se registró el 22 de diciembre: es la F1 de «Fechas al activar»
volver=f'<div style="display: flex">{clara("Volver","PanelBodegas.dc.html","back")}</div>'
def ficha(plan,e,frase): return f'<section style="{CARD}; padding: 16px 18px; display: flex; flex-direction: column; gap: 6px"><h1 style="margin: 0; font-size: 22px; line-height: 1.3; font-weight: 700">Bodega Rosita</h1><span style="font-size: 15px; color: {MUT}">900 000 001 · {plan}</span>{estado(e,frase)}<span style="font-size: 14px; color: {MUT}">Registrada el 22/12/2026</span></section>'
def pago(que,cuando,deshecho=False,ultimo=False):
    tacha=f'text-decoration: line-through; color: {MUT}; ' if deshecho else ''
    marca=f'<span style="flex: none; padding: 3px 10px; border-radius: 13px; background: rgba(21,51,43,0.1); font-size: 14px; font-weight: 600">Deshecho</span>' if deshecho else ''
    boton=f'<a href="PanelDeshacer.dc.html" style="align-self: flex-start; margin-top: 6px; min-height: 48px; box-sizing: border-box; padding: 4px 22px; border-radius: 24px; border: 1.5px solid {RED}; background: #ffffff; color: {RED}; font-size: 16px; font-weight: 600; text-decoration: none; display: flex; align-items: center">Deshacer</a>' if ultimo else ''
    return f'<li style="{CARD}; padding: 12px 16px; display: flex; flex-direction: column; gap: 3px"><span style="display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 4px 6px"><strong style="font-size: 16px; line-height: 1.4; font-weight: 600; {tacha}">{que}</strong>{marca}</span><span style="font-size: 14px; color: {MUT}">Anotado el {cuando}. Usuario: ejemplo</span>{boton}</li>'
def una(clave,arriba,pagos,**k): pagina(clave,'Bodega Rosita',volver+arriba+btn("Activar o ampliar","PanelActivar.dc.html")+h2("Pagos anotados")+pagos,**k)
lista=lambda *p: f'<ul style="margin: 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 10px">{"".join(p)}</ul>'
PRUEBA=ficha("Negocio","En prueba","Prueba hasta el 06/01/2027")
UN_MES="1 mes · Básico · S/&nbsp;30.00"
una('PanelBodega',PRUEBA,f'<p style="margin: 0; font-size: 16px; color: {MUT}">Todavía no hay pagos.</p>')
una('PanelBodegaPagos',ficha("Básico","Activa","Pagado hasta el 06/03/2027"),lista(pago(UN_MES,"01/02/2027",ultimo=True),pago("1 mes · Básico · Sin cobro","28/12/2026"),pago("12 meses · Básico · S/&nbsp;30.00","28/12/2026",True)))
pregunta=f'<div aria-hidden="true" style="position: absolute; inset: 0; background: rgba(14,42,34,0.35)"></div><section role="alertdialog" aria-label="¿Deshacer este pago?" style="position: absolute; left: 0; right: 0; bottom: 0; box-sizing: border-box; padding: 24px 20px 20px; border-radius: 30px 30px 0 0; background: linear-gradient(160deg, #e3f3ec, #fbf0e5); display: flex; flex-direction: column; gap: 14px"><h2 style="margin: 0; font-size: 22px; line-height: 1.3; font-weight: 700; text-align: center">¿Deshacer este pago?</h2><p style="margin: 0; padding: 0 4px; font-size: 16px; line-height: 1.5">Volverá al plan Negocio, hasta el 06/01/2027. Los celulares que se cerraron tienen que entrar otra vez.</p><button type="button" style="min-height: 56px; border-radius: 28px; border: 1.5px solid {RED}; background: #ffffff; color: {RED}; font: inherit; font-size: 17px; font-weight: 600">Sí, deshacer</button>{btn("No","PanelBodegaPagos.dc.html",False)}</section>'
una('PanelDeshacer',ficha("Básico","Activa","Pagado hasta el 06/02/2027"),lista(pago(UN_MES,"28/12/2026",ultimo=True)),over=pregunta)

# 42 Activar
def plan(nombre,cuantos,on): return f'<div role="radio" aria-checked="{"true" if on else "false"}" style="min-height: 52px; box-sizing: border-box; padding: 8px {15 if on else 16}px; border-radius: 18px; border: {"2px solid "+GRN if on else "1px solid #ffffff"}; background: {"#ffffff" if on else "rgba(255,255,255,0.7)"}; display: flex; align-items: center; gap: 12px; font-size: 16px"><span aria-hidden="true" style="width: 24px; height: 24px; flex: none; box-sizing: border-box; border-radius: 50%; border: {"7px solid "+GRN if on else "2px solid #8fa59b"}; background: #ffffff"></span><span><strong style="font-weight: 600">{nombre}:</strong> {cuantos}</span></div>'
pregunta_=lambda t,dentro,gap=8: f'<div role="group" aria-label="{t}" style="display: flex; flex-direction: column; gap: {gap}px"><h2 style="margin: 0; font-size: 16px; font-weight: 600">{t}</h2>{dentro}</div>'
def meses(on): return '<div role="radiogroup" style="display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 6px">'+''.join(f'<button type="button" role="radio" aria-checked="{"true" if n==on else "false"}" style="height: 48px; padding: 0; border-radius: 16px; border: 1px solid #ffffff; background: {GB if n==on else "rgba(255,255,255,0.82)"}; color: {"#ffffff" if n==on else INK}; font: inherit; font-size: 16px; font-weight: 600">{n}</button>' for n in range(1,13))+'</div>'
def activar(clave,elegido=None,cuantos=None,monto='',debajo='',botones='',quieto=False,**k):
    casilla=re.sub(r'<label(.*?)<span style="font-size: 14px; font-weight: 500">.*?</span>',r'<label\1',field("¿Cuánto te pagó?",monto,"S/",big=True).replace('type="text"','type="text" inputmode="decimal" aria-label="¿Cuánto te pagó?"'),count=1)
    preguntas=pregunta_("¿Qué plan?",plan("Básico","un celular",elegido=="Básico")+plan("Negocio","hasta 5 celulares",elegido=="Negocio"))+pregunta_("¿Cuántos meses?",meses(cuantos))+pregunta_("¿Cuánto te pagó?",casilla+hint("Si no le cobraste, escribe 0."),6)
    quien=f'<div style="display: flex; flex-direction: column; gap: 4px"><h1 style="margin: 0; font-size: 22px; line-height: 1.3; font-weight: 700">Bodega Rosita</h1><span style="font-size: 14px; color: {MUT}">900 000 001 · Negocio</span>{estado("En prueba","Prueba hasta el 06/01/2027")}</div>'
    if quieto: preguntas=f'<div aria-disabled="true" style="opacity: 0.5; display: flex; flex-direction: column; gap: 14px">{preguntas}</div>'
    pagina(clave,'Activar',quien+preguntas+debajo+pila(*botones,gap=8),**k)
si=btn("Sí, activar","PanelBodegaPagos.dc.html"); cancelar=clara("Cancelar","PanelBodega.dc.html")
queda=verde("Quedará en plan Básico hasta el 06/02/2027.").replace('font-size: 14px','font-size: 16px; font-weight: 600')
cierra=f'<div role="status" style="padding: 10px 16px; border-radius: 16px; background: {AMB_SUAVE}; color: {AMB}; font-size: 15px; line-height: 1.45; font-weight: 500">Se cerrará en sus celulares, menos en el último que usó el dueño.</div>'
resumen=pila(queda,cierra,gap=8)
activar('PanelActivar',botones=(apagado(si),cancelar))
CON=dict(elegido="Básico",cuantos=1,monto="30.00")
activar('PanelActivarResumen',**CON,debajo=resumen,botones=(si,cancelar))
activar('PanelActivarChico',**CON,debajo=resumen,botones=(si,cancelar),tam=CHICO,sube=210)
activar('PanelActivarDuda',**CON,quieto=True,debajo=mal("No sabemos si se guardó. Toca «Probar de nuevo»: no se anotará dos veces."),botones=(btn("Probar de nuevo","PanelBodegaPagos.dc.html"),cancelar))
