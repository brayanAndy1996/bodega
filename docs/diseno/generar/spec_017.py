"""Spec 017: avisos, lista de compras, mínimo y vencimiento. Por revisar por el usuario. Los productos son los de «Qué se avisa» de `valores.md`, vistos el martes 22 de diciembre."""
from kit import *
from aprobadas import field, hint, price, seg, sheet
from spec_003 import aviso
from spec_004 import cabeza as cabeza_productos, casilla
from spec_005 import acciones, alto, codigo, cuadro, cuadros, escaner, tarjeta, verde
from spec_007 import apagado
from spec_009 import vacio
from spec_010 import numeros
from spec_014 import AMB, fijo
from spec_015 import barra as barra_015, buscar, cuadricula, hoy_vendiste, lo_mas, sin_codigo

barra=lambda activa: barra_015(activa).replace('InicioI.dc','InicioJ.dc').replace('02i-inicio','02j-inicio')
pila=lambda *p,gap=6: f'<div style="display: flex; flex-direction: column; gap: {gap}px">{"".join(p)}</div>'

# 17b Avisos. Debajo de la etiqueta de P17, la letra sube a 14
ROJO,AMBAR=("#fbe0d6","#94280f"),("#fdebcf",AMB)
def fila(imagen,nombre,debajo,texto,rojo=False,sub_rojo=None):
    f,c=ROJO if rojo else AMBAR
    sub=RED if (rojo if sub_rojo is None else sub_rojo) else MUT
    return f'<a href="ProductoE.dc.html" style="{CARD}; padding: 9px 12px 9px 9px; display: flex; align-items: center; gap: 11px; color: {INK}; text-decoration: none">{pic(imagen,56,42)}<span style="flex: 1; min-width: 0"><strong style="display: block; font-size: 15px; font-weight: 600; line-height: 1.3">{nombre}</strong><span style="display: block; font-size: 14px; line-height: 1.35; color: {sub}">{debajo}</span></span><span style="padding: 5px 10px; border-radius: 13px; background: {f}; color: {c}; font-size: 14px; font-weight: 600; white-space: nowrap">{texto}</span></a>'
arroz=fila("arroz","Arroz Costeño 1 kg","Stock: 0","Agotado",True)
gaseosa=fila("gaseosa","Gaseosa 500 ml","Stock: 2","Quedan 2")
acaban=[arroz,fila("baguette","Pan francés","Stock: −2","Faltan registrar 2",True),fila("galleta","Galletas Soda x 6","Stock: 15","Quedan 15"),gaseosa,fila("caja","Mantequilla","Stock: 1","Queda 1"),fila("papa","Papa amarilla","Stock: 2.5 kg","Quedan 2.5 kg")]
SACA,OFRECE="Sácalo de la venta","Ofrécelo primero"
jugo=fila("jugo","Jugo de manzana 1 L",SACA,"Venció ayer",True)
queso=fila("queso","Queso fresco",OFRECE,"En 3 días")
vencen=[fila("caja","Mantequilla",SACA,"Venció hace 2 días",True),jugo,fila("huevo","Huevo",OFRECE,"Vence hoy"),queso,fila("leche","Yogurt",OFRECE,"En 15 días")]
assert (len(acaban),len(vencen))==(6,5)
enviar=ghost("Enviar lista de compras","#","share")
sin_contar=f'<div style="padding: 0 6px">{hint("2 productos están sin contar. Cuéntalos y la app te avisará.")}</div>'
consejo=f'<div style="{CARD}; padding: 14px 16px; display: flex; align-items: center; gap: 14px">{im("calendario",46)}<div style="flex: 1">{hint("Pon la fecha de vencimiento al registrar un producto y la app te avisa 15 días antes.",INK)}</div></div>'
nada=lambda t: f'<div role="status" style="{CARD}; padding: 14px 16px; display: flex; align-items: center; gap: 12px; font-size: 15px; line-height: 1.45"><span style="width: 32px; height: 32px; flex: none; border-radius: 50%; background: #d6eee4; display: flex; align-items: center; justify-content: center">{ic("check",18,GRN,2.8)}</span>{t}</div>'
arriba=top("Avisos","InicioJ.dc.html")
sep='<div style="height: 2px"></div>'
def avisos(clave,uno,otro,gap=11,tam=(W,H),sube=0):
    dentro=arriba+h2("Se están acabando")+uno+sep+h2("Vencimientos")+otro+consejo
    if sube: dentro=f'<div style="margin-top: -{sube}px; display: flex; flex-direction: column; gap: {gap}px">{dentro}</div>'
    screen(clave,'Avisos',dentro,gap=gap,over=barra("Inicio"),tam=tam)
todo=("".join(acaban)+enviar+sin_contar,"".join(vencen))
avisos('AvisosB',*todo)
avisos('AvisosAbajo',*todo,sube=612)
avisos('AvisosNada',nada("No se está acabando nada."),nada("Nada vence en los próximos 15 días."))
necesita=f'<div style="text-align: center">{hint("Necesita internet")}</div>'
avisos('AvisosSinInternet',arroz+gaseosa+pila(apagado(enviar),necesita)+sin_contar,jugo+queso)
avisos('AvisosChico',arroz+gaseosa+enviar+sin_contar,jugo+queso,gap=9,tam=CHICO)

# 02j Inicio: la campana en el lugar de P2 y «Ajustes» a su izquierda, de 48
def saludo(cuantos=0,nombre="Bodega Rosita",largo=False):
    n=f'<span style="position: absolute; top: -5px; right: -5px; min-width: 24px; height: 24px; box-sizing: border-box; padding: 0 6px; border-radius: 12px; background: #c2401f; color: #ffffff; font-size: 14px; font-weight: 600; display: flex; align-items: center; justify-content: center">{cuantos}</span>' if cuantos else ''
    campana=rnd("bell",f"Avisos: {cuantos} por revisar" if cuantos else "Avisos","AvisosB.dc.html",48).replace('</a>',n+'</a>')
    # Un nombre que no cabe en un renglón: dos, un poco más chicos y sin el dibujo de la tienda
    letra="font-size: 16px; line-height: 1.25; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden" if largo else "font-size: 20px; line-height: 1.2"
    return f'<header style="display: flex; align-items: center; justify-content: space-between; gap: 10px"><div style="flex: 1; min-width: 0; display: flex; align-items: center; gap: 10px">{"" if largo else im("tienda",44)}<div style="min-width: 0"><p style="margin: 0; font-size: 14px; color: {MUT}">Buenos días</p><h1 style="margin: 0; font-weight: 600; {letra}">{nombre}</h1></div></div><div style="display: flex; gap: 8px">{rnd("gear","Ajustes","Ajustes.dc.html",48)}{campana}</div></header>'
inicio=lambda s: s+buscar+hoy_vendiste()+sin_codigo+cuadricula()+lo_mas
screen('InicioJ','Inicio',inicio(saludo(4)),gap=12,over=barra("Inicio"))
screen('InicioSinAvisos','Inicio',inicio(saludo()),gap=12,over=barra("Inicio"))
LARGO="Bodega y Librería Santa Rosa de la Unión"
assert len(LARGO)==40
screen('InicioNombreLargo','Inicio',inicio(saludo(4,LARGO,True)).replace('align-items: baseline; justify-content: space-between; gap: 10px','align-items: baseline; justify-content: space-between; gap: 4px; white-space: nowrap'),gap=10,over=barra("Inicio"),tam=CHICO)

# 09f Productos
def filtros(on,a=6,v=5): return '<div style="display: flex; gap: 8px; margin: 0 -20px; padding: 0 20px; overflow: hidden">'+''.join(f'<button type="button" aria-pressed="{"true" if i==on else "false"}" style="min-height: 48px; padding: 0 14px; flex: none; border-radius: 24px; border: 1px solid #ffffff; background: {GB if i==on else "rgba(255,255,255,0.78)"}; color: {"#ffffff" if i==on else INK}; font: inherit; font-size: 14px; font-weight: 600; white-space: nowrap">{t}</button>' for i,t in enumerate(["Todos","Se acaban"+(f" · {a}" if a else ""),"Por vencer"+(f" · {v}" if v else "")]))+'</div>'
def productos(clave,on,lista,**n): screen(clave,'Productos',cabeza_productos+casilla+filtros(on,**n)+lista,gap=12,over=barra("Productos"))
productos('ProductosF',0,tarjeta("arroz","Arroz Costeño 1 kg","Agotado","S/ 5.60",RED)+tarjeta("lata","Atún","Quedan 10","S/ 5.50")+tarjeta("galleta","Galletas Soda x 6","Solo quedan 15","S/ 3.50",RED)+tarjeta("gaseosa","Gaseosa 500 ml","Solo quedan 2","S/ 3.00",RED)+tarjeta("huevo","Huevo","Sin contar","S/ 0.60")+tarjeta("jugo","Jugo de manzana 1 L","Quedan 6","S/ 4.80")+tarjeta("leche","Leche Gloria 400 g","Quedan 24","S/ 4.50"))
productos('ProductosVencen',2,tarjeta("caja","Mantequilla","Venció hace 2 días","S/ 5.20",RED)+tarjeta("jugo","Jugo de manzana 1 L","Venció ayer","S/ 4.80",RED)+tarjeta("huevo","Huevo","Vence hoy","S/ 0.60",AMB)+tarjeta("queso","Queso fresco","Vence en 3 días","S/ 22.00",AMB)+tarjeta("leche","Yogurt","Vence en 15 días","S/ 6.50",AMB))
productos('ProductosAcabanVacio',1,vacio("canasta","No se está acabando nada."),a=0)

# 11e Producto nuevo: mínimo y fecha, al final
def fecha(titulo,d,m,a,debajo='',antes=''):
    def c(nombre,v): return f'<label style="min-width: 0; display: flex; flex-direction: column; gap: 3px"><span style="font-size: 14px; color: {MUT}">{nombre}</span><input type="text" inputmode="numeric" value="{v}" style="width: 100%; height: 52px; box-sizing: border-box; padding: 0 6px; border-radius: 16px; background: rgba(255,255,255,0.9); border: 1px solid #ffffff; outline: 0; font: inherit; font-size: 18px; font-weight: 600; text-align: center; color: {INK}"></label>'
    return f'<div role="group" aria-label="{titulo}" style="display: flex; flex-direction: column; gap: 6px"><span style="font-size: 14px; font-weight: 500">{titulo}</span>{antes}<div style="display: grid; grid-template-columns: 1fr 1fr 1.3fr; gap: 10px">{c("Día",d)}{c("Mes",m)}{c("Año",a)}</div>{debajo}</div>'
VENCE="¿Cuándo vence? (opcional)"
minimo=field("Avísame cuando queden (opcional)","5",post="unidades")
def nuevo(clave,cuerpo,sube,pie,tam=(W,H),gap=15): screen(clave,'Producto nuevo',f'<div style="margin-top: -{sube}px; display: flex; flex-direction: column; gap: {gap}px">{top("Producto nuevo","ProductosF.dc.html")}{cuerpo}</div>',gap=gap,over=pie,tam=tam)
campos=pila(field("Código de barras","7751271021975",ph="Escanea o escribe",extra=escaner),hint("¿No tiene código? Déjalo vacío y la app crea uno."))+field("Nombre","Leche Gloria 400 g")+seg(["Por unidad","Por kilo"]).replace('min-height: 44px','min-height: 48px')+pila(f'<div style="display: flex; gap: 12px">{field("Precio de venta","4.50","S/")}{field("Te costó","4.20","S/")}</div>',hint("Ganas S/ 0.30 por unidad.",GRN))+pila(field("¿Cuántos tienes ahora?","24",post="unidades"),hint("Si no lo sabes, déjalo vacío y cuéntalo después. Si no queda nada, escribe 0."))
guardar=btn("Guardar producto","ProductoE.dc.html")
SI_VACIO=hint("Si lo dejas vacío, te avisa cuando se acabe.")
nuevo('ProductoNuevoE',campos+minimo+fecha(VENCE,"31","3","27",hint("Vence el 31 de marzo de 2027, en 99 días.",INK)),114,fijo(guardar))
mal=aviso("Ese día no existe. Revísalo.").replace('padding: 12px 16px','padding: 8px 14px')
nuevo('ProductoNuevoChico',campos+pila(minimo.replace('value="5"','value=""'),SI_VACIO)+fecha(VENCE,"29","2","2027",mal),584,f'<div style="position: absolute; left: 0; right: 0; bottom: 236px; padding: 8px 20px 10px; background: #fffdfb">{guardar}</div>{numeros}',CHICO,12)

# 12d Llegó mercadería: la fecha, entre el proveedor y el precio
def titulo(hay): return f'<div style="display: flex; align-items: center; gap: 10px">{pic("leche",50,38)}<div style="flex: 1; min-width: 0"><h2 style="margin: 0; font-size: 20px; line-height: 1.3; font-weight: 600">Llegó mercadería</h2><span style="font-size: 15px; color: {MUT}">Leche Gloria 400 g · hay&nbsp;{hay}</span></div>{rnd("close","Cerrar","ProductoE.dc.html",48)}</div>'
def alta(clave,hay,cuerpo,arriba_,sube=0,tam=(W,H),gap=10):
    cuerpo=f'<div style="flex: 1; min-height: 0; overflow: hidden; margin: 0 -20px; padding: 0 20px"><div style="margin-top: -{sube}px; display: flex; flex-direction: column; gap: {gap}px">{cuerpo}</div></div>'
    screen(clave,'Llegó mercadería',leche_alta,over=f'<div aria-hidden="true" style="position: absolute; inset: 0; background: rgba(14,42,34,0.45)"></div><section role="dialog" aria-label="Llegó mercadería" style="position: absolute; left: 0; right: 0; top: {arriba_}px; bottom: 0; box-sizing: border-box; padding: 14px 20px 20px; border-radius: 30px 30px 0 0; background: linear-gradient(160deg, #e3f3ec, #fbf0e5); display: flex; flex-direction: column; gap: 12px"><span aria-hidden="true" style="align-self: center; width: 44px; height: 5px; flex: none; border-radius: 3px; background: #b5c8bf"></span>{titulo(hay)}{cuerpo}{btn("Sumar 10 al stock","ProductoE.dc.html")}</section>',tam=tam)
leche_alta=alto("leche","Leche Gloria 400 g","Se vende por unidad","S/&nbsp;4.50").replace("font-size: 30px;","font-size: 30px; white-space: nowrap;")
LLEGO="¿Cuándo vence lo que llegó? (opcional)"
def llegada(f): return field("¿Cuánto llegó?","10",post="unidades",big=True)+field("¿Cuánto pagaste por todo? (opcional)","42.00","S/",big=True)+verde("Cada uno te costó S/&nbsp;4.20 y ganas S/&nbsp;0.30.")+field("¿A quién le compraste? (opcional)","Distribuidora de ejemplo")+f+field("Precio de venta","4.50","S/",big=True)
alta('LlegoD',24,llegada(fecha(LLEGO,"10","1","27",hint("Vence el 10 de enero de 2027, en 19 días.",INK),hint("Lo que ya tienes vence el 24 de diciembre de 2026. Te avisará por lo que venza primero."))),44,gap=12)
alta('LlegoChico',0,llegada(fecha(LLEGO,"","","",'',hint("Lo que vencía el 24 de diciembre de 2026 ya se acabó. Escribe la fecha de lo nuevo."))),14,sube=176,tam=CHICO)

# 10e Detalle: la fecha, en su propio renglón
vence=f'<p style="margin: -12px 0 0; font-size: 15px; color: {MUT}">Vence el 24 de diciembre de 2026</p>'
screen('ProductoE','Detalle del producto',leche_alta+vence+cuadros(cuadro("24","en stock"),cuadro("S/ 4.20","te cuesta"),cuadro("S/ 0.30","ganas c/u",GRN))+acciones()+codigo("7751271021975","Código de fábrica"),gap=14,over=barra("Productos"))
