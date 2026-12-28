"""Spec 022: «Mi plan», los avisos antes de vencer y «Solo ver». Por revisar por el usuario. Textos: `valores.md`. Ningún precio, y el aviso nunca en rojo."""
from kit import *
from aprobadas import hint
from spec_002 import link
from spec_003 import fila, icono
from spec_005 import acciones, cuadro, cuadros
from spec_006 import claro
from spec_007 import apagado, bodega, hueco, pantalla, salir
from spec_009 import vacio
from spec_012 import arriba as arriba_venta, boton_imprimir, cab_c, carmen, dos, enviar, h2, movimientos, recordar, registrar, renglon, rojo_texto, una
from spec_014 import AMB, AMB_SUAVE, CIERRE, cab as cab_revisar, fijo, marcada, revise
from spec_015 import buscar, enlace, hoy_vendiste, sin_codigo
from spec_017 import barra, filtros, pila, saludo
from spec_018 import cabeza, casilla, con_etiqueta, encendida, grande
from spec_019 import LLENO, RED, detalle, elegida, formulario, imprimible, mas, sueltos, t, u
from spec_021 import escribir
from spec_028 import guardados

# 47 Mi plan
GRIS='rgba(21,51,43,0.08)'
ETIQUETAS={"En prueba":("#dfe3f3","#34406f"),"Activo":("#d6eee4","#0a5a41"),"Terminó":(AMB_SUAVE,AMB),"Solo ver":("rgba(21,51,43,0.12)",INK)}
CELULARES={"Negocio":"Hasta 5 celulares a la vez","Básico":"Un celular a la vez. Si entras en otro, este se cierra."}
OTRO={"Negocio":"También hay plan Básico: un celular a la vez.","Básico":"También hay plan Negocio: hasta 5 celulares a la vez."}
def plan(clave,nombre,etiqueta,texto,contacto=True,tam=(W,H)):
    chico=tam==CHICO; f,c=ETIQUETAS[etiqueta]; p=12 if chico else 16
    tarjeta=lambda dentro,gap=8: f'<section style="{CARD}; padding: {p}px 16px; display: flex; flex-direction: column; gap: {gap}px">{dentro}</section>'
    parte=lambda x: f'<h2 style="margin: 0; font-size: 17px; line-height: 1.35; font-weight: 600">{x}</h2>'
    si=lambda x: f'<li style="display: flex; gap: 10px; font-size: 15px; line-height: 1.45"><span style="flex: none; padding-top: 1px">{ic("check",20,GRN,2.6)}</span><span>{x}</span></li>'
    arriba=tarjeta(f'<div style="display: flex; align-items: center; justify-content: space-between; gap: 10px"><strong style="font-size: 22px; line-height: 1.3; font-weight: 700">Plan {nombre}</strong><span style="flex: none; padding: 4px 12px; border-radius: 14px; background: {f}; color: {c}; font-size: 14px; font-weight: 600">{etiqueta}</span></div><p style="margin: 0; font-size: {15 if chico else 16}px; line-height: 1.5">{texto}</p>',4 if chico else 8)
    incluye=tarjeta(parte("Qué incluye")+f'<ul style="margin: 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 6px">{si(CELULARES[nombre])}{si("Ventas, stock, fiados, gastos, resumen y etiquetas")}</ul>'+hint(OTRO[nombre]))
    seguir=tarjeta(parte("Para seguir o cambiar de plan")+f'<p style="margin: 0; font-size: 15px; line-height: 1.5">Habla con quien te alquila la app. Cuando lo active, tu celular se entera solo.</p>'+(escribir if contacto else ''),6 if chico else 10)
    screen(clave,'Mi plan',cabeza("Mi plan","AjustesG.dc.html")+arriba+incluye+seguir,gap=10 if chico else 14,tam=tam)
ACTIVO="Lo tienes hasta el 6 de febrero de 2027."
VER="Terminó el 6 de febrero de 2027. Puedes ver todo lo tuyo, pero no vender ni anotar. Tus datos siguen guardados."
plan('MiPlanPrueba',"Negocio","En prueba","Tu prueba gratis termina el 6 de enero de 2027.")
plan('MiPlan',"Negocio","Activo",ACTIVO)
plan('MiPlanChico',"Negocio","Activo",ACTIVO,tam=CHICO)
plan('MiPlanBasico',"Básico","Activo",ACTIVO,contacto=False)
plan('MiPlanGracia',"Negocio","Terminó","Terminó el 6 de febrero de 2027. Puedes seguir vendiendo hasta el 11 de febrero de 2027.")
plan('MiPlanSoloVer',"Negocio","Solo ver",VER)
plan('MiPlanSoloVerChico',"Negocio","Solo ver",VER,tam=CHICO)
screen('MiPlanSinInternet','Mi plan',cabeza("Mi plan","AjustesG.dc.html")+vacio("celular","Necesitas internet para ver tu plan.",btn("Probar de nuevo","MiPlan.dc.html",st="align-self: stretch")),gap=16)

# 02m Inicio. Con un aviso, «Hoy vendiste» va más baja y sin la canasta: así la cuadrícula casi no se mueve
def aviso_plan(texto,icono_="fecha"): return f'<a href="MiPlan.dc.html" style="padding: 9px 12px 9px 14px; min-height: 48px; border-radius: 16px; background: {GRIS}; box-sizing: border-box; color: {INK}; text-decoration: none; display: flex; align-items: center; gap: 12px; font-size: 14px; line-height: 1.45">{ic(icono_,24,GRN if icono_=="check" else MUT)}<span style="flex: 1">{texto}</span>{ic("next",20,INK)}</a>'
baja=f'<section aria-label="Ventas de hoy" style="padding: 9px 18px 0; border-radius: 22px; box-sizing: border-box; background: linear-gradient(115deg, #cdeadf 0%, #e6f2ea 55%, #fbe3d2 100%); border: 1px solid rgba(255,255,255,0.9); box-shadow: 0 8px 22px rgba(31,84,68,0.08)"><div role="text" aria-label="Hoy vendiste S/ 57.50" style="display: flex; align-items: baseline; justify-content: space-between; gap: 10px"><span style="font-size: 15px">Hoy vendiste</span><strong style="font-size: 25px; line-height: 1.25; font-weight: 700">S/ 57.50</strong></div><div style="display: flex; gap: 22px">{enlace("Ver resumen","ResumenB.dc.html")}{enlace("Ver ventas","Ventas.dc.html")}</div></section>'
def inicio(clave,aviso_,tam=(W,H)):
    chico=tam==CHICO
    codigo_=sin_codigo.replace('gap: 10px','gap: 4px; white-space: nowrap') if chico else sin_codigo
    screen(clave,'Inicio',saludo(4)+(aviso_plan(*aviso_).replace('padding: 9px 12px','padding: 7px 12px') if chico else aviso_plan(*aviso_))+buscar+baja+codigo_+sueltos+mas,gap=8 if chico else 10,over=barra("Inicio"),tam=tam)
PRONTO=("Tu prueba gratis termina el 6 de enero. Toca para ver tu plan.",)
inicio('InicioTermina',PRONTO)
inicio('InicioTerminaChico',PRONTO,CHICO)
TERMINO=("Tu plan terminó. Puedes vender hasta el 11 de febrero. Toca para ver tu plan.",)
inicio('InicioTermino',TERMINO)
inicio('InicioTerminoChico',TERMINO,CHICO)
inicio('InicioPlanNuevo',("Listo. Tu plan es Básico, hasta el 6 de febrero.","check"))

# La tarjeta, como la de los 3 días. A 360×640 va sin su dibujo
probar=lambda f: f("Probar de nuevo","InicioK.dc.html")
def solo_ver(dueno=True,debajo='',chico=False):
    texto="Tu plan terminó el 6 de febrero. Puedes ver todo lo tuyo, pero no vender ni anotar. Tus datos siguen guardados." if dueno else "Por ahora no se puede vender ni anotar. Avísale al dueño."
    dibujo='' if chico else f'<div style="display: flex; justify-content: center">{im("calendario",92,"filter: drop-shadow(0 12px 12px rgba(60,50,30,0.2))")}</div>'
    extra=f'<p style="margin: 0; font-size: 14px; line-height: 1.5; color: {MUT}; text-wrap: balance">{debajo}</p>' if debajo else ''
    botones=btn("Ver mi plan","MiPlanSoloVer.dc.html")+probar(claro) if dueno else probar(btn)
    return f'<section style="{CARD}; border-radius: 26px; padding: {18 if chico else 22}px 20px 18px; display: flex; flex-direction: column; gap: 12px">{dibujo}<div role="status" style="text-align: center; display: flex; flex-direction: column; gap: 8px"><h2 style="margin: 0; font-size: 21px; line-height: 1.35; font-weight: 700; text-wrap: balance">Tu bodega está en «Solo&nbsp;ver»</h2><p style="margin: 0; font-size: 16px; line-height: 1.5; text-wrap: balance">{texto}</p>{extra}</div>{botones}</section>'
def ver_inicio(clave,tam=(W,H),**k): screen(clave,'Inicio',saludo(4)+solo_ver(chico=tam==CHICO,**k)+hoy_vendiste(),gap=14,over=barra("Inicio"),tam=tam)
ver_inicio('InicioSoloVer')
# El caso más alto: ya se tocó «Probar de nuevo»
ver_inicio('InicioSoloVerChico',CHICO,debajo="Todavía no está activo.")
ver_inicio('InicioSoloVerOtro',dueno=False)
ver_inicio('InicioSoloVerSinInternet',debajo="Para saber si ya se activó, conéctate a internet.")
screen('EscanearSoloVer','Escanear',cabeza("Escanear","InicioSoloVer.dc.html")+hueco(12)+solo_ver(),gap=16)

# Lo de anotar, a la vista y apagado. Una línea por pantalla
NO_ANOTAR="En «Solo ver» no se puede anotar."
linea=renglon(NO_ANOTAR)
apaga=lambda html,trozo: html.replace(trozo,f'<span aria-disabled="true" style="opacity: 0.4; display: flex">{trozo}</span>') if html.count(trozo)==1 else 1/0
def enlace_de(html,etiqueta):
    i=html.index(f'aria-label="{etiqueta}"'); i=html.rindex('<a ',0,i); return html[i:html.index('</a>',i)+4]
sin_mas=apaga(con_etiqueta,enlace_de(con_etiqueta,"Producto nuevo"))
screen('ProductosSoloVer','Productos',sin_mas+f'<div style="margin: -2px 0">{hint(NO_ANOTAR)}</div>'+casilla+filtros(0)+u("arroz","Arroz Costeño 1 kg","Agotado","S/ 5.60",RED)+t("lata","Atún","Quedan 10","S/ 5.50")+u("galleta","Galletas Soda x 6","Solo quedan 15","S/ 3.50",RED)+u("gaseosa","Gaseosa 500 ml","Solo quedan 2","S/ 3.00",RED)+t("huevo","Huevo","Sin contar","S/ 0.60")+u("jugo","Jugo de manzana 1 L","Quedan 6","S/ 4.80"),gap=12,over=barra("Productos"))
screen('ProductoSoloVer','Detalle del producto',apaga(detalle,enlace_de(detalle,"Editar producto"))+cuadros(cuadro("24","en stock"),cuadro("S/ 4.20","te cuesta"),cuadro("S/ 0.30","ganas c/u",GRN))+pila(apagado(acciones()),linea)+imprimible,gap=9,over=barra("Productos"))
formulario('ProductoNuevoSoloVer',elegida,**LLENO,precio="4.50",tam=CHICO,gap=9,pie=linea)
p=f'{ROOT}/../fuente/{NOMBRES["ProductoNuevoSoloVer"]}.html'; h=open(p).read()
g=btn("Guardar producto",NOMBRES["ProductoG"]+".html"); assert h.count(g)==1; open(p,'w').write(h.replace(g,apagado(g)))
cab_cuenta=grande(cab_c()); lapiz_=enlace_de(cab_cuenta,"Corregir a Sra. Carmen")
screen('CuentaSoloVer','Cuenta',apaga(cab_cuenta,lapiz_)+carmen.replace("987 654 321","900 000 005")+pila(apagado(registrar),linea)+recordar+movimientos+dos,gap=14,over=barra("Fiados"))
screen('VentaSoloVer','Venta',grande(arriba_venta)+una,gap=14,over=foot(enviar+boton_imprimir+f'<div style="margin: -4px 0; text-align: center">{apagado(rojo_texto("Anular venta","VentaPregunta.dc.html","margin-bottom: -12px"))}{hint(NO_ANOTAR)}</div>'))

# 18g Ajustes: «Mi plan» va primero, tras el nombre de la bodega
nombres=fila(icono("search"),"Nombres automáticos","Los busca en internet por su código")[:-len('</div>')]+encendida+'</div>'
filas_=bodega+fila(icono("fecha"),"Mi plan","Negocio, hasta el 6 de febrero",True,"MiPlan.dc.html")+nombres+fila(icono("tag"),"Tamaño de etiquetas","Hoja A4",True,"EtiquetasB.dc.html")+fila(icono("print"),"Tiquetera","Impresora 58 · papel angosto",True,"Tiquetera.dc.html")+fila(icono("lock"),"Cambiar mi PIN","Te pedirá el PIN de ahora",True,"CambiarPinC.dc.html")+fila(icono("phone"),"Celulares con tu cuenta","Mira cuáles están abiertos",True,"Celulares.dc.html")+salir("Para volver necesitas tu celular y tu PIN")
screen('AjustesG','Ajustes',cabeza("Ajustes","InicioK.dc.html")+guardados+f'<div style="{CARD}; padding: 6px 12px">{filas_}</div>{pantalla}',gap=14)

# 34b Por revisar: el motivo nuevo, siempre el último
EN_VER="Se hizo cuando tu bodega ya estaba en «Solo ver»."
screen('MarcadasSoloVer','Ventas por revisar',grande(cab_revisar)+h2("Nuevas")+marcada("Leche Gloria 400 g y 3 más","ayer, 6:40 p. m. · Yape / Plin","S/ 17.00",EN_VER+" Está en tus cuentas.")+marcada("Pan francés","ayer, 7:10 p. m. · Efectivo","S/ 1.50",CIERRE+" Si no la conoces, anúlala.",EN_VER+" Está en tus cuentas.")+h2("Ya las revisaste")+marcada("Queso fresco","ayer, 9:00 a. m. · Efectivo","S/ 5.00",EN_VER,nueva=False,anulada=True),gap=12,over=fijo(revise("Ya revisé las 2")))
