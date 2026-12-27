"""Spec 018: etiquetas en PDF y nombres automáticos. Por revisar por el usuario. Medidas, textos y barras: `valores.md`."""
from kit import *
from aprobadas import field, hint, seg
from spec_003 import aviso, fila, icono
from spec_004 import cabeza as cabeza_productos, casilla
from spec_005 import acciones, alto, codigo, cuadro, cuadros, escaner, tarjeta
from spec_007 import apagado, bodega, necesita, pantalla, salir
from spec_010 import letras, numeros
from spec_014 import fijo
from spec_017 import barra, filtros, pila
from spec_028 import giro, guardados, llave

# Los productos con código creado por la app, en el orden de «Productos»
def con_control(c): return c+str(-sum(int(d)*(3 if i%2 else 1) for i,d in enumerate(c))%10)
propio=lambda n: con_control(f"241386{n:06d}")
HUEVO=("huevo","Huevo","S/ 0.60",propio(3))
PAN=("baguette","Pan francés","S/ 0.30",propio(1))
PAPA=("papa","Papa amarilla","S/ 3.50 el kilo",propio(5))
QUESO=("queso","Queso fresco","S/ 22.00 el kilo",propio(6))
LECHE=("leche","Leche Gloria 400 g","S/ 4.50","7751271021975")
assert (PAN[3],PAPA[3])==("2413860000017","2413860000055")

grande=lambda t: t.replace('width: 46px; height: 46px','width: 48px; height: 48px').replace('min-height: 44px','min-height: 48px')
cabeza=lambda titulo,vuelve: grande(top(titulo,vuelve))

# 13b Etiquetas. La muestra es la de P13, con la letra de 14: no va a escala, el papel sí
def muestra(*productos,modulo=1.5):
    una=lambda p: f'<div style="padding: 9px 4px 7px; border-radius: 10px; background: #ffffff; display: flex; flex-direction: column; align-items: center; gap: 2px; white-space: nowrap"><span style="font-size: 14px; line-height: 1.3; font-weight: 600">{p[1]}</span><strong style="font-size: 17px; line-height: 1.2; font-weight: 700">{p[2]}</strong><span style="height: 30px; margin-top: 3px">{bars(p[3],30,modulo)}</span><span style="font-size: 14px; line-height: 1.3; letter-spacing: 1px">{p[3]}</span></div>'
    ancho='repeat(2, minmax(0, 1fr))' if len(productos)>1 else '158px'
    return f'<div style="padding: 12px; border-radius: 20px; background: rgba(11,110,80,0.14); display: grid; grid-template-columns: {ancho}; justify-content: center; gap: 10px">{"".join(map(una,productos))}</div>'
def cantidad(q,nombre,escribiendo=False):
    b=lambda i,l: f'<button type="button" aria-label="{l}" style="width: 48px; height: 48px; padding: 0; border: 0; background: transparent; display: flex; align-items: center; justify-content: center{"; opacity: 0.35" if q==0 and i=="minus" else ""}">{ic(i,18,GRN,2.4)}</button>'
    borde=f'2px solid {GRN}' if escribiendo else '1px solid #b5c8bf'
    return f'<div style="flex: none; display: flex; align-items: center">{b("minus","Quitar una")}<input type="text" inputmode="numeric" aria-label="Cuántas etiquetas de {nombre}" value="{q}" style="width: 48px; height: 48px; box-sizing: border-box; padding: 0; border-radius: 14px; border: {borde}; outline: 0; background: #ffffff; font: inherit; font-size: 17px; font-weight: 600; text-align: center; color: {INK}">{b("plus","Agregar una")}</div>'
# En 360 de ancho el dibujo va sin su marco: así el precio por kilo cabe en un renglón
def fila_etiqueta(p,q,chico=False,escribiendo=False):
    dibujo=im(p[0],32) if chico else pic(p[0],50,38)
    return f'<div style="{CARD}; min-height: 66px; padding: 7px {4 if chico else 6}px 7px {10 if chico else 8}px; display: flex; align-items: center; gap: {8 if chico else 10}px">{dibujo}<div style="flex: 1; min-width: 0"><strong style="display: block; font-size: 15px; font-weight: 600; line-height: 1.3">{p[1]}</strong><span style="font-size: 14px; color: {MUT}; white-space: nowrap">{p[2]}</span></div>{cantidad(q,p[1],escribiendo)}</div>'
ELIGE=hint("Elige cuántas quieres. Se crea un PDF para imprimir en casa o en una librería.")
TAMANOS=(("Hoja A4","Entran 44 en cada hoja. Recorta por las líneas."),("Carta","Entran 40 en cada hoja. Recorta por las líneas."),("Etiquetera","Para rollo de etiquetas de 50 × 25 mm."))
tamanos=lambda k: pila(grande(seg([t for t,_ in TAMANOS],k)),hint(TAMANOS[k][1]))
CREADOS="Códigos creados por la app"
crear=lambda n: btn(f"Crear {n} etiqueta{'' if n==1 else 's'}" if n else "Crear etiquetas","#")
def etiquetas(clave,cuantas,k=0,de_detalle=None,pie=None,vuelve="ProductosG.dc.html",gap=12):
    lista=list(zip((HUEVO,PAN,PAPA,QUESO),cuantas))
    elegidas=[de_detalle] if de_detalle else [p for p,q in lista if q] or [p for p,_ in lista]
    total=sum(cuantas)+bool(de_detalle)
    este=h2("Este producto")+fila_etiqueta(de_detalle,1) if de_detalle else ''
    screen(clave,'Etiquetas',cabeza("Etiquetas",vuelve)+ELIGE+muestra(*elegidas[:2])+tamanos(k)+este+h2(CREADOS)+pila(*(fila_etiqueta(p,q) for p,q in lista),gap=10),gap=gap,over=fijo(pie(crear(total)) if pie else crear(total)))
etiquetas('EtiquetasB',(8,12,4,0))
etiquetas('EtiquetasCero',(0,0,0,0),1,pie=apagado)
etiquetas('EtiquetasDetalle',(0,0,0,0),2,LECHE,vuelve="ProductoF.dc.html")
etiquetas('EtiquetasSinInternet',(8,12,4,0),pie=lambda b: necesita("Necesitas internet para crear etiquetas.")+apagado(b))
screen('EtiquetasVacia','Etiquetas',f'{cabeza("Etiquetas","ProductosG.dc.html")}<div role="status" style="padding: 60px 10px 0; display: flex; flex-direction: column; align-items: center; gap: 18px; text-align: center">{im("impresora",150,"filter: drop-shadow(0 16px 16px rgba(60,50,30,0.2))")}<p style="margin: 0; font-size: 20px; line-height: 1.4; font-weight: 600">Todavía no hay códigos creados por la app.</p><p style="margin: 0; font-size: 16px; line-height: 1.5; color: {MUT}">Registra un producto sin código y la app le pone uno.</p></div>')
# Con el teclado, el botón sube con él y la casilla que se escribe queda a la vista
con_teclado=lambda dentro,teclado,alto_: f'<div style="position: absolute; left: 0; right: 0; bottom: {alto_}px; box-sizing: border-box; padding: 8px 20px 10px; background: #fffdfb; display: flex; flex-direction: column; gap: 8px">{dentro}</div>{teclado}'
MUCHAS=(120,80,12,0)
assert sum(MUCHAS)>200
filas_chicas=pila(*(fila_etiqueta(p,q,True,p is PAN) for p,q in zip((HUEVO,PAN,PAPA,QUESO),MUCHAS)),gap=8)
screen('EtiquetasChico','Etiquetas',f'<div style="margin-top: -393px; display: flex; flex-direction: column; gap: 12px">{cabeza("Etiquetas","ProductosG.dc.html")}{ELIGE}{muestra(HUEVO,PAN,modulo=1)}{tamanos(0)}{h2(CREADOS)}{filas_chicas}</div>',over=con_teclado(aviso("Puedes hacer hasta 200 por vez. Baja alguna.").replace('padding: 12px 16px','padding: 8px 14px')+apagado(crear(sum(MUCHAS))),numeros,236),tam=CHICO)

# 09g Productos: la etiqueta de P9, junto al «+»
mas=cabeza_productos[cabeza_productos.index('<a href="ProductoNuevoB'):cabeza_productos.index('</header>')]
con_etiqueta=cabeza_productos.replace(mas,f'<div style="display: flex; gap: 10px">{rnd("tag","Etiquetas","EtiquetasB.dc.html",48)}{mas}</div>').replace('ProductoNuevoB.dc','ProductoNuevoF.dc')
t=lambda *a: tarjeta(*a).replace('ProductoC.dc','ProductoF.dc')
screen('ProductosG','Productos',con_etiqueta+casilla+filtros(0)+t("arroz","Arroz Costeño 1 kg","Agotado","S/ 5.60",RED)+t("lata","Atún","Quedan 10","S/ 5.50")+t("galleta","Galletas Soda x 6","Solo quedan 15","S/ 3.50",RED)+t("gaseosa","Gaseosa 500 ml","Solo quedan 2","S/ 3.00",RED)+t("huevo","Huevo","Sin contar","S/ 0.60")+t("jugo","Jugo de manzana 1 L","Quedan 6","S/ 4.80")+t("leche","Leche Gloria 400 g","Quedan 24","S/ 4.50"),gap=12,over=barra("Productos"))

# 10f Detalle: el botón va dentro de la tarjeta del código
imprimir=ghost("Imprimir etiqueta","EtiquetasDetalle.dc.html","tag","align-self: stretch; margin-top: 4px; background: #d6eee4; border-color: #d6eee4")
con_boton=lambda tarjeta_: tarjeta_[:-len('</div>')]+imprimir+'</div>'
leche=grande(alto("leche",LECHE[1],"Se vende por unidad","S/&nbsp;4.50")).replace("font-size: 30px;","font-size: 30px; white-space: nowrap;")
screen('ProductoF','Detalle del producto',leche+cuadros(cuadro("24","en stock"),cuadro("S/ 4.20","te cuesta"),cuadro("S/ 0.30","ganas c/u",GRN))+acciones()+con_boton(codigo(LECHE[3],"Código de fábrica")),gap=12,over=barra("Productos"))

# 11f Producto nuevo: el nombre que llega solo
DE_AFUERA="7750000000014"
nombre_de=lambda debajo,valor='': pila(field("Nombre",valor),debajo)
enlace=lambda t: f'<span style="color: {GRN}; font-weight: 600; text-decoration: underline; text-underline-offset: 2px">{t}</span>'
# Toda la nota abre el enlace: un renglón de 14 solo sería muy bajo para el dedo
llego=f'<a href="https://world.openfoodfacts.org/product/{DE_AFUERA}" role="link" style="min-height: 48px; display: block; font-size: 14px; line-height: 1.6; color: {MUT}; text-decoration: none">Lo encontramos en {enlace("Open Food Facts")}. Revísalo y corrígelo si hace falta.</a>'
busca=f'<div role="status" style="display: flex; align-items: center; gap: 8px">{giro}{hint("Buscando el nombre…")}</div>'
casilla_codigo=pila(field("Código de barras",DE_AFUERA,ph="Escanea o escribe",extra=escaner),hint("¿No tiene código? Déjalo vacío y la app crea uno."))
lo_demas=grande(seg(["Por unidad","Por kilo"]))+f'<div style="display: flex; gap: 12px">{field("Precio de venta","","S/")}{field("Te costó","","S/")}</div>'+pila(field("¿Cuántos tienes ahora?","",post="unidades"),hint("Si no lo sabes, déjalo vacío y cuéntalo después. Si no queda nada, escribe 0."))+field("Avísame cuando queden (opcional)","",post="unidades")
guardar=btn("Guardar producto","ProductoF.dc.html")
screen('ProductoNuevoF','Producto nuevo',cabeza("Producto nuevo","ProductosG.dc.html")+casilla_codigo+nombre_de(llego,"Leche evaporada Vaquita 400 g")+lo_demas,gap=15,over=fijo(guardar))
escribiendo=nombre_de(busca).replace('border: 1px solid #ffffff',f'border: 2px solid {GRN}')
screen('ProductoNuevoBuscando','Producto nuevo',f'<div style="margin-top: -107px; display: flex; flex-direction: column; gap: 12px">{cabeza("Producto nuevo","ProductosG.dc.html")}{casilla_codigo}{escribiendo}{lo_demas}</div>',over=con_teclado(guardar,letras.replace('Buscar','Listo'),270),tam=CHICO)

# 18f Ajustes: «Nombres automáticos» y «Tamaño de etiquetas», en el orden de P18
encendida=llave.replace('#a9bdb5',GRN).replace('left: 3px','right: 3px')
def ajustes(clave,encendido,sube=0,tam=(W,H)):
    chico=tam==CHICO
    nombres=fila(icono("search"),"Nombres automáticos","Los busca en internet por su código").replace('<div style="',f'<div role="switch" aria-checked="{"true" if encendido else "false"}" style="',1)
    nombres=nombres[:-len('</div>')]+(encendida if encendido else llave)+'</div>'
    filas_=bodega+nombres+fila(icono("tag"),"Tamaño de etiquetas","Hoja A4",True,"EtiquetasB.dc.html")+fila(icono("print"),"Tiquetera","Impresora 58 · papel angosto",True,"Tiquetera.dc.html")+fila(icono("lock"),"Cambiar mi PIN","Te pedirá el PIN de ahora",True,"CambiarPin.dc.html")+fila(icono("phone"),"Celulares con tu cuenta","Mira cuáles están abiertos",True,"Celulares.dc.html")+salir("Para volver necesitas tu celular y tu PIN")
    if chico: filas_=filas_.replace('gap: 14px','gap: 10px')
    # Cada enlace mide 48 de alto; la frase es una sola
    toca=lambda t,href: f'<a href="{href}" style="min-width: 48px; min-height: 48px; display: inline-flex; align-items: center; font-size: 14px">{enlace(t)}</a>'
    fuente=f'<div style="padding: 0 6px; display: flex; flex-wrap: wrap; align-items: center; column-gap: 4px; font-size: 14px; line-height: 1.45; color: {MUT}"><span>Los nombres automáticos vienen de</span><span style="margin-top: -10px; display: flex; align-items: center; white-space: nowrap">{toca("Open Food Facts","https://world.openfoodfacts.org")}<span>, con la licencia&nbsp;</span>{toca("ODbL","https://opendatacommons.org/licenses/odbl/1-0/").replace("min-width: 48px","margin-left: -11px; min-width: 48px; justify-content: flex-end")}<span>.</span></span></div>'
    screen(clave,'Ajustes',f'<div style="margin-top: -{sube}px; display: flex; flex-direction: column; gap: 14px">{cabeza("Ajustes","InicioJ.dc.html")}{guardados}<div style="{CARD}; padding: 6px 12px">{filas_}</div>{pantalla}{fuente}</div>',tam=tam)
ajustes('AjustesF',True,76)
ajustes('AjustesFChico',False,tam=CHICO)

# El papel: la hoja A4 a escala y una etiqueta de cerca. 1 = 1 mm
valores=open(f'{ROOT}/../../specs/018-etiquetas-y-nombres/contrato/valores.md').read()
def modulos(c): return [(int(x),int(n)) for x,n in re.findall(r'M(\d+) 0h(\d+)v',bars(c))]
def tira(c):
    s=['0']*95
    for x,n in modulos(c): s[x:x+n]='1'*n
    return ''.join(s)
for c,esperada in re.findall(r'^(\d{13}) ([01]{95})$',valores,re.M): assert tira(c)==esperada
PT=25.4/72; MODULO,BLANCO,BARRAS,ALTO=0.375,8.0,12.4,8.6
def letra(t,puntos,peso,base): return f'<text x="25" y="{base}" text-anchor="middle" font-size="{puntos*PT:.3f}" font-weight="{peso}">{t}</text>'
def etiqueta(p): return letra(p[1],7.5,600,5.1)+letra(p[2],10.5,700,10.8)+''.join(f'<rect x="{BLANCO+x*MODULO:g}" y="{BARRAS}" width="{n*MODULO:g}" height="{ALTO}"/>' for x,n in modulos(p[3]))+letra(p[3],7,600,23.6)
# La línea mide 0.3 puntos; en la hoja achicada se dibuja de 0.3 mm, o no se vería
def lineas(x,y,columnas,filas_,grueso): return f'<path d="{"".join(f"M{x} {y+25*f}h{50*columnas}" for f in range(filas_+1))}{"".join(f"M{x+50*c} {y}v{25*filas_}" for c in range(columnas+1))}" fill="none" stroke="#8c8c8c" stroke-width="{grueso}"/>'
veinticuatro=[HUEVO]*8+[PAN]*12+[PAPA]*4
IZQ,ARR=5,11
hoja=''.join(f'<g transform="translate({IZQ+50*(i%4)} {ARR+25*(i//4)})">{etiqueta(p)}</g>' for i,p in enumerate(veinticuatro))+lineas(IZQ,ARR,4,6,0.3)
SOMBRA='background: #ffffff; box-shadow: 0 14px 30px rgba(40,50,40,0.22); display: block; overflow: visible'
dibujo=lambda ancho,a,b,dentro,texto: f'<svg role="img" aria-label="{texto}" width="{ancho}" viewBox="0 0 {a} {b}" font-family="Poppins" fill="#000000" text-rendering="geometricPrecision" style="{SOMBRA}">{dentro}</svg>'
pie_de=lambda t: f'<span style="font-size: 14px; color: {MUT}">{t}</span>'
CERCA=50*2.5/MODULO  # cada módulo, 5 puntos justos de la imagen
open(f'{ROOT}/../fuente/papel-de-etiquetas.html','w').write(f'<!doctype html>\n<html lang="es"><head><meta charset="utf-8"><title>Hoja de etiquetas</title><link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Poppins:wght@400;500;600;700&display=swap"></head><body style="margin: 0"><div style="width: {W}px; height: {H}px; box-sizing: border-box; font-family: Poppins, system-ui, sans-serif; background: {BG}; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 8px">{pie_de("Hoja A4 con 24 etiquetas")}{dibujo(354,210,297,hoja,"Hoja A4 con 24 etiquetas")}<span style="height: 6px"></span>{pie_de("Una de cerca: 50 × 25 mm")}{dibujo(f"{CERCA:.2f}",50,25,etiqueta(PAPA)+lineas(0,0,1,1,round(0.3*PT,3)),"Etiqueta de Papa amarilla")}</div></body></html>\n')
