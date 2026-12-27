"""Spec 015: resumen y ganancia, y «Hoy vendiste» y «Lo más vendido» en Inicio. Por revisar por el usuario. Las cifras son las del martes de `valores.md`."""
from kit import *
from aprobadas import price, seg
from spec_006 import nota, saludo, suelto, ver
from spec_007 import que_abre
from spec_009 import vacio
from spec_010 import barra as barra_010

entero=lambda t: t.replace('S/ ','S/&nbsp;')
# La barra, ya con «Resumen». Fondo entero: lo que se desliza por debajo no se trasluce
def barra(activa):
    on=activa=="Resumen"; c=GRN if on else MUT
    punto=f'<a href="ResumenB.dc.html"{" aria-current=\"page\"" if on else ""} style="min-height: 56px; color: {c}; font-size: 14px; font-weight: {600 if on else 500}; text-decoration: none; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px">{ic("chart",24,c,2.2 if on else 1.8)}<span>Resumen</span></a>'
    antes=barra_010(activa)
    con=antes.replace('<span></span></nav>',punto+'</nav>').replace('background: rgba(255,255,255,0.93)','background: #ffffff').replace('InicioG.dc','InicioI.dc')
    assert con.count('min-height: 56px')==4 and 'rgba(255,255,255,0.93)' not in con
    return con

# 16b Resumen
cabeza=f'<header style="display: flex; align-items: center; justify-content: space-between"><h1 style="margin: 0; font-size: 26px; font-weight: 700">Resumen</h1>{rnd("gear","Ajustes","Ajustes.dc.html")}</header>'
# Más baja en el celular chico, y con los dos avisos: así las barras se ven enteras
def vendiste(monto,baja=False):
    alto,arriba,letra,lado=(100,14,34,80) if baja else (128,22,38,104)
    return f'<section style="position: relative; height: {alto}px; box-sizing: border-box; padding: {arriba}px 20px; border-radius: 24px; overflow: hidden; background: linear-gradient(115deg, #cdeadf 0%, #e9f2ea 55%, #fbe0cd 100%); border: 1px solid #ffffff; box-shadow: 0 8px 22px rgba(31,84,68,0.08)"><p style="margin: 0; font-size: 15px">Vendiste</p><p style="margin: 0; font-size: {letra}px; line-height: 1.25; font-weight: 700; white-space: nowrap">{monto}</p>{im("monedas",lado,f"position: absolute; right: 16px; top: {(alto-2-lado)//2}px")}</section>'
def cuadros(ganancia,ventas,efectivo):
    # `ganancia`: su monto; None, no se sabe; False, quien no es dueño
    primero=[] if ganancia is False else [("—","ganancia",INK)] if ganancia is None else [(ganancia[1:],"pérdida",RED)] if ganancia[0]=='−' else [(ganancia,"ganancia",GRN)]
    todos=primero+[(ventas,"venta" if ventas=="1" else "ventas",INK),(efectivo,"en efectivo",INK)]
    return f'<div style="display: grid; grid-template-columns: repeat({len(todos)}, minmax(0, 1fr)); gap: 10px">'+''.join(f'<div style="{CARD}; padding: 10px 4px; text-align: center; white-space: nowrap"><strong style="display: block; font-size: 18px; line-height: 1.3; font-weight: 700; color: {c}">{a}</strong><span style="font-size: 14px; color: {MUT}">{b}</span></div>' for a,b,c in todos)+'</div>'
CORTOS=("mié","jue","vie","sáb","dom","lun","hoy"); LARGOS=("miércoles","jueves","viernes","sábado","domingo","lunes","hoy")
SEMANA=(61.20,50.40,79.80,87.50,54.00,76.30,57.50)
def alturas(v):
    tope=max(v); return [0 if x==0 else max(4,int(x*88/tope+0.5)) for x in v]
assert alturas(SEMANA)==[62,51,80,88,54,77,58]
def barras(v=SEMANA):
    def una(d,h):
        on=d=="hoy"; raya='height: 2px; border-radius: 1px; background: #8fa59b' if h==0 else f'height: {h}px; border-radius: {min(6,h)}px {min(6,h)}px 0 0; background: {GRN if on else "#9fcfbb"}'
        return f'<div style="display: flex; flex-direction: column; align-items: center; justify-content: flex-end; gap: 6px"><div style="width: 24px; {raya}"></div><span style="font-size: 14px; line-height: 1.3; font-weight: {600 if on else 400}; color: {INK if on else MUT}">{d}</span></div>'
    dichos=", ".join(f"{d} S/ {x:.2f}" for d,x in zip(LARGOS,v))
    return f'<div style="{CARD}; padding: 12px 14px 10px"><h2 style="margin: 0 0 8px; font-size: 15px; font-weight: 600">Últimos 7 días</h2><div role="img" aria-label="Ventas por día: {dichos}" style="height: 112px; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr))">{"".join(una(d,h) for d,h in zip(CORTOS,alturas(v)))}</div></div>'
# Un nombre largo ocupa dos renglones como máximo; la cantidad no se parte
def producto(i,n,s,p): return f'<div style="padding: 5px 0; min-height: 36px; display: flex; align-items: center; gap: 12px">{im(i,36)}<span style="flex: 1; min-width: 0; font-size: 15px; line-height: 1.35; font-weight: 500">{n} <span style="font-size: 14px; font-weight: 400; color: {MUT}; white-space: nowrap">· {s}</span></span>{price(p)}</div>'
def mas_vendiste(*l): return f'<div style="{CARD}; padding: 12px 16px 9px"><h2 style="margin: 0 0 4px; font-size: 15px; font-weight: 600">Lo que más vendiste</h2>{"".join(producto(*x) for x in l)}</div>'
def cuadrar(*l): return f'<div style="{CARD}; padding: 14px 16px 6px"><h2 style="margin: 0 0 2px; font-size: 15px; font-weight: 600">Para cuadrar tu caja</h2>'+''.join(f'<p style="margin: 0; padding: 8px 0; font-size: 15px; line-height: 1.45{"; border-top: 1px solid rgba(21,51,43,0.1)" if i else ""}">{entero(t)}</p>' for i,t in enumerate(l))+'</div>'
sin_costo=nota(entero("S/ 4.90 de lo que vendiste no tiene costo anotado. No está en tu ganancia."))
de_hoy=mas_vendiste(("leche","Leche Gloria 400 g","5","S/ 22.50"),("lata","Salsa de tomate","3","S/ 8.40"),("gaseosa","Gaseosa 500 ml","2","S/ 6.00"))
FIADO="{} de lo que vendiste fue fiado."; PAGOS="S/ 8.50 del efectivo son pagos de fiados."
caja=cuadrar(FIADO.format("S/ 15.00"),PAGOS,"Anulaste S/ 2.30 en efectivo de ventas de antes. Si lo devolviste, réstalo de tu caja.")
def resumen(clave,cuerpo,periodo=0,tam=(W,H),sube=0):
    chico=tam==CHICO
    dentro=cabeza+(seg(["Hoy","7 días","Este mes"],periodo) if periodo is not None else '')+cuerpo
    if sube: dentro=f'<div style="margin-top: -{sube}px; display: flex; flex-direction: column; gap: 11px">{dentro}</div>'
    screen(clave,'Resumen',dentro,gap=8 if chico else 11,over=barra("Resumen"),tam=tam)
martes=cuadros("S/ 14.25","5","S/ 24.70")
hoy=vendiste("S/ 57.50")+martes+sin_costo+barras()+de_hoy+caja
resumen('ResumenB',hoy)
resumen('ResumenAbajo',hoy,sube=266)
resumen('ResumenSemana',vendiste("S/ 466.70")+cuadros("S/ 126.60","18","S/ 267.60")+sin_costo+barras()+mas_vendiste(("queso","Queso fresco","13.301 kg","S/ 292.63"),("leche","Leche Gloria 400 g","29","S/ 130.50"),("papa","Papa amarilla","3.126 kg","S/ 10.94"))+cuadrar(FIADO.format("S/ 23.57"),PAGOS),1)
# «Otro monto» no es un producto: con solo eso, no hay «Lo que más vendiste»
SOLO_HOY=lambda x: (0,)*6+(x,)
resumen('ResumenSinCosto',vendiste("S/ 3.00")+cuadros(None,"1","S/ 3.00")+nota("No se sabe cuánto ganaste: lo que vendiste no tiene costo anotado. Escribe cuánto te cuesta cada producto y lo sabrás en tus próximas ventas.")+barras(SOLO_HOY(3.00)))
resumen('ResumenPerdida',vendiste("S/ 4.50")+cuadros("−S/ 0.50","1","S/ 0.00")+barras(SOLO_HOY(4.50))+mas_vendiste(("leche","Leche Gloria 400 g","1","S/ 4.50")))
resumen('ResumenVacio',vendiste("S/ 0.00")+cuadros("S/ 0.00","0","S/ 0.00")+barras(SEMANA[:6]+(0,))+f'<div style="{CARD}; padding: 16px; display: flex; align-items: center; gap: 16px">{im("canasta",84,"filter: drop-shadow(0 8px 8px rgba(60,50,30,0.2))")}<p style="margin: 0; font-size: 18px; line-height: 1.4; font-weight: 600">Hoy todavía no hay ventas.</p></div>')
por_enviar=que_abre("<strong style='font-weight: 600'>Faltan enviar 2 ventas.</strong> No están en esta suma.","save")
resumen('ResumenSinInternet',vendiste("S/ 57.50",True)+nota("Sin internet. Puede faltar lo último que se vendió.","offline")+por_enviar+martes+sin_costo+barras()+de_hoy)
resumen('ResumenSinCifras',vacio("celular","Para ver tu resumen necesitas internet.",btn("Probar de nuevo","ResumenB.dc.html",st="align-self: stretch")),None)
resumen('ResumenSinGanancia',vendiste("S/ 57.50")+cuadros(False,"5","S/ 24.70")+barras()+de_hoy+caja)
resumen('ResumenChico',vendiste("S/ 57.50",True)+martes+sin_costo.replace('padding: 12px 16px','padding: 9px 14px')+barras()+de_hoy,tam=CHICO)

# 02i Inicio. La tarjeta mide lo mismo que «Última venta»: 148. El dibujo queda sobre los dos botones
def enlace(t,href): return f'<a href="{href}" style="min-height: 48px; display: flex; align-items: center; gap: 5px; color: {GRN}; font-size: 15px; font-weight: 600; text-decoration: none; white-space: nowrap">{t} {ic("arrow",18,GRN,2.2)}</a>'
def hoy_vendiste(sin_contar=''):
    debajo=f'<p style="margin: 0; font-size: 14px; line-height: 20px; color: {MUT}">{sin_contar}</p>' if sin_contar else ''
    return f'''<section aria-label="Ventas de hoy" style="position: relative; height: 148px; box-sizing: border-box; padding: 12px 18px 3px; border-radius: 22px; overflow: hidden; display: flex; flex-direction: column; background: linear-gradient(115deg, #cdeadf 0%, #e6f2ea 55%, #fbe3d2 100%); border: 1px solid rgba(255,255,255,0.9); box-shadow: 0 8px 22px rgba(31,84,68,0.08)"><div role="text" aria-label="Hoy vendiste S/ 57.50"><p style="margin: 0; font-size: 14px; line-height: 20px">Hoy vendiste</p><p style="margin: 0; font-size: 31px; line-height: 1.25; font-weight: 700">S/ 57.50</p></div>{debajo}<div style="margin-top: auto; display: flex; gap: 22px">{enlace("Ver resumen","ResumenB.dc.html")}{enlace("Ver ventas","Ventas.dc.html")}</div>
<div aria-hidden="true">{im("lechuga",48,"position: absolute; right: 66px; top: 10px; transform: rotate(-12deg)")}{im("baguette",54,"position: absolute; right: 12px; top: 5px; transform: rotate(-28deg)")}{im("canasta",82,"position: absolute; right: 22px; top: 20px")}</div></section>'''
buscar=search("Buscar por nombre o código")
sin_codigo=h2("Sin código de barras",f'<span style="font-size: 14px; color: {MUT}">Toca para agregar</span>')
otro=f'<button type="button" aria-label="Agregar otro monto" style="border: 0; padding: 0; background: transparent; font: inherit; color: {INK}; display: flex; flex-direction: column; align-items: center; gap: 5px"><span style="width: 64px; height: 64px; box-sizing: border-box; border-radius: 16px; border: 1.5px dashed {GRN}; display: flex; align-items: center; justify-content: center">{ic("plus",24,GRN,2.2)}</span><span style="font-size: 14px; line-height: 1.25; font-weight: 500">Otro monto</span></button>'
SUELTOS=[("bolsa","Bolsa chica","S/ 0.20"),("galleta","Galleta suelta","S/ 0.50"),("huevo","Huevo","S/ 0.60"),("jabon","Jabón cortado","S/ 3.00"),("baguette","Pan francés","S/ 0.30"),("papa","Papa amarilla","S/ 3.50 el kilo"),("queso","Queso fresco","S/ 22.00 el kilo")]
def cuadricula(van={}): return f'<div style="display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px 8px">{"".join(suelto(*p,van.get(p[1],0)) for p in SUELTOS)}{otro}</div>'
# El «+» va arriba: junto al precio, uno de S/ 22.00 no cabe. Es un dibujo: se toca la tarjeta entera
def vendido(i,n,p,dicho=''): return f'<button type="button" aria-label="Agregar {n}, {p}{dicho}" style="{CARD}; padding: 9px 10px; font: inherit; color: {INK}; text-align: left; display: flex; flex-direction: column; gap: 3px"><span style="align-self: stretch; display: flex; align-items: flex-start; justify-content: space-between">{im(i,50)}<span style="width: 30px; height: 30px; border-radius: 50%; background: {GB}; display: flex; align-items: center; justify-content: center">{ic("plus",17,"#ffffff",2.6)}</span></span><span style="flex: 1; font-size: 14px; line-height: 1.25; font-weight: 500">{n}</span><strong style="font-size: 15px; line-height: 1.35; font-weight: 600; white-space: nowrap">{p}</strong></button>'
todos=f'<a href="ProductosD.dc.html" style="margin: -14px 0; min-height: 48px; color: {GRN}; font-size: 14px; font-weight: 600; text-decoration: none; display: flex; align-items: center">Ver todos</a>'
lo_mas=f'<div style="display: flex; align-items: center; justify-content: space-between; gap: 10px"><h2 style="margin: 0; font-size: 17px; font-weight: 600">Lo más vendido</h2>{todos}</div><div style="display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px">{vendido("queso","Queso fresco","S/ 22.00"," el kilo")}{vendido("leche","Leche Gloria 400 g","S/ 4.50")}{vendido("papa","Papa amarilla","S/ 3.50"," el kilo")}</div>'
screen('InicioI','Inicio',saludo+buscar+hoy_vendiste()+sin_codigo+cuadricula()+lo_mas,gap=12,over=barra("Inicio"))
# 50 panes: S/ 15.00. «Lo más vendido» sigue abajo, al deslizar
screen('InicioPorEnviar','Inicio',saludo+que_abre("Sin internet. Puedes seguir vendiendo.<br><strong style='font-weight: 600'>Faltan enviar 2 ventas.</strong>")+buscar+hoy_vendiste("Sin contar 2 por enviar")+sin_codigo+cuadricula({"Pan francés":50}),gap=12,over=foot(ver,74)+barra("Inicio"))
screen('InicioChico','Inicio',saludo+buscar+hoy_vendiste()+sin_codigo.replace('gap: 10px','gap: 4px; white-space: nowrap')+cuadricula()+lo_mas,gap=14,over=barra("Inicio"),tam=CHICO)
