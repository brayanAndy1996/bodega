"""Spec 004: productos y escáner, sin stock, costo, fotos ni venta. Por revisar por el usuario."""
from kit import *
from aprobadas import corner, field, hint, price, seg
from spec_003 import aviso

def barra(activa):
    def punto(texto,icono,destino):
        c=GRN if texto==activa else MUT; actual=' aria-current="page"' if texto==activa else ''
        return f'<a href="{destino}.dc.html"{actual} style="min-height: 56px; color: {c}; font-size: 14px; font-weight: {600 if texto==activa else 500}; text-decoration: none; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px">{ic(icono,24,c,2.2 if texto==activa else 1.8)}<span>{texto}</span></a>'
    centro=f'<a href="EscanearB.dc.html" aria-label="Escanear" style="justify-self: center; margin-top: -30px; width: 68px; height: 68px; border-radius: 50%; background: {GB}; border: 5px solid #ffffff; box-sizing: border-box; box-shadow: 0 10px 22px rgba(10,100,73,0.35); display: flex; align-items: center; justify-content: center">{ic("scan",29,"#ffffff",2)}</a>'
    return f'<nav aria-label="Secciones" style="position: absolute; left: 0; right: 0; bottom: 0; height: 82px; box-sizing: border-box; padding: 8px 10px 12px; border-radius: 28px 28px 0 0; background: rgba(255,255,255,0.93); box-shadow: 0 -8px 24px rgba(31,84,68,0.09); display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); align-items: center">{punto("Productos","box","ProductosB")}{centro}{punto("Ajustes","gear","AjustesB")}</nav>'

# 03b Escanear
def camara(alto,ayuda,medio):
    marco='' if not ayuda else f'''<div aria-hidden="true" style="position: absolute; left: 42px; right: 42px; top: 38px; bottom: 62px">{corner("left: 0; top: 0; border: solid #ffffff; border-width: 4px 0 0 4px; border-radius: 14px 0 0 0")}{corner("right: 0; top: 0; border: solid #ffffff; border-width: 4px 4px 0 0; border-radius: 0 14px 0 0")}{corner("left: 0; bottom: 0; border: solid #ffffff; border-width: 0 0 4px 4px; border-radius: 0 0 0 14px")}{corner("right: 0; bottom: 0; border: solid #ffffff; border-width: 0 4px 4px 0; border-radius: 0 0 14px 0")}<span style="position: absolute; left: 12px; right: 12px; top: 50%; height: 3px; border-radius: 2px; background: #63e6b4; box-shadow: 0 0 14px #63e6b4"></span></div><p style="position: absolute; left: 20px; right: 20px; bottom: 18px; margin: 0; text-align: center; color: #ffffff; font-size: 15px; font-weight: 500">{ayuda}</p>'''
    return f'<div style="position: relative; height: {alto}px; border-radius: 28px; overflow: hidden; background: radial-gradient(circle at 30% 20%, #5b8778, #21463b 70%, #16332b); box-shadow: 0 12px 28px rgba(20,60,48,0.25); display: flex; align-items: center; justify-content: center">{medio}{marco}</div>'
etiqueta=lambda codigo:f'<div aria-hidden="true" style="width: 200px; height: 160px; margin-top: -22px; border-radius: 14px; background: linear-gradient(160deg, #ffffff, #e9eef0); box-shadow: 0 16px 30px rgba(0,0,0,0.35); transform: rotate(-4deg); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px">{bars(codigo,98,1.7)}<span style="font-size: 13px; letter-spacing: 2px; color: {INK}">{codigo}</span></div>'
rayo=rnd("light","Prender la luz","#")
arriba=lambda r=rayo: top("Escanear","ProductosB.dc.html",r)
escribir=ghost("Escribir el número","EscanearEscribir.dc.html","edit")
screen('EscanearB','Escanear',f'''{arriba()}
{camara(430,"Apunta al código de barras",etiqueta("7751271021975"))}
<a href="ProductoB.dc.html" style="padding: 10px 14px 10px 10px; border-radius: 20px; background: {GB}; color: #ffffff; text-decoration: none; display: flex; align-items: center; gap: 12px; box-shadow: 0 10px 22px rgba(10,100,73,0.25)">{pic("leche",60,46)}<div role="status" style="flex: 1; min-width: 0"><strong style="display: block; font-size: 17px; font-weight: 600">Leche Gloria 400 g</strong><span style="font-size: 15px">S/ 4.50 · por unidad</span></div>{ic("next",22,"#ffffff",2.2)}</a>''',gap=16,over=foot(escribir))
screen('EscanearNoExiste','Escanear',f'''{arriba()}
{camara(376,"Apunta al código de barras",etiqueta("7750182002837"))}
<section style="{CARD}; padding: 16px 18px 18px; display: flex; flex-direction: column; gap: 14px"><div role="status"><strong style="display: block; font-size: 18px; font-weight: 600">No está en tus productos</strong><span style="font-size: 15px; letter-spacing: 1px; color: {MUT}">7750182002837</span></div>{btn("Crear producto","ProductoNuevoB.dc.html")}</section>''',gap=16,over=foot(escribir))
permiso=f'<div style="padding: 0 34px; display: flex; flex-direction: column; align-items: center; gap: 18px; text-align: center; color: #ffffff"><span style="width: 74px; height: 74px; border-radius: 50%; background: rgba(255,255,255,0.16); display: flex; align-items: center; justify-content: center">{ic("cam",36,"#ffffff")}</span><p style="margin: 0; font-size: 18px; line-height: 1.45; font-weight: 500">Para escanear, permite usar la cámara.</p><a href="EscanearB.dc.html" style="min-height: 52px; padding: 0 26px; border-radius: 26px; background: #ffffff; color: {GRN}; font-size: 16px; font-weight: 600; text-decoration: none; display: flex; align-items: center">Permitir cámara</a></div>'
screen('EscanearSinPermiso','Escanear',f'''{arriba("")}
{camara(430,"",permiso)}''',gap=16,over=foot(escribir))
screen('EscanearEscribir','Escanear',f'''{arriba()}
{camara(296,"Apunta al código de barras",etiqueta("7751271021975"))}
<section style="{CARD}; padding: 16px 18px 18px; display: flex; flex-direction: column; gap: 14px">{field("Número del código","7751271021970")}{aviso("Ese número está incompleto o tiene una cifra mal. Revísalo.")}{btn("Buscar","EscanearB.dc.html")}</section>''',gap=16)

# 09b Productos
def tarjeta(imagen,nombre,forma,precio):
    return f'<a href="ProductoB.dc.html" style="{CARD}; padding: 9px 14px 9px 9px; display: flex; align-items: center; gap: 12px; color: {INK}; text-decoration: none">{pic(imagen,56,42)}<div style="flex: 1; min-width: 0"><strong style="display: block; font-size: 15px; font-weight: 600; line-height: 1.3">{nombre}</strong><span style="font-size: 14px; color: {MUT}">{forma}</span></div>{price(precio)}</a>'
cabeza=f'<header style="display: flex; align-items: center; justify-content: space-between; gap: 12px"><div><h1 style="margin: 0; font-size: 26px; line-height: 1.25; font-weight: 700">Productos</h1><span style="font-size: 14px; color: {MUT}">Bodega Rosita</span></div><a href="ProductoNuevoB.dc.html" aria-label="Producto nuevo" style="width: 48px; height: 48px; flex: none; border-radius: 50%; background: {GB}; box-shadow: 0 8px 18px rgba(10,100,73,0.28); display: flex; align-items: center; justify-content: center">{ic("plus",23,"#ffffff",2.4)}</a></header>'
casilla=search("Buscar por nombre o código")
lista=[("arroz","Arroz Costeño 1 kg","Por unidad","S/ 5.60"),("galleta","Galletas Soda x 6","Por unidad","S/ 3.50"),("gaseosa","Gaseosa 500 ml","Por unidad","S/ 3.00"),("leche","Leche Gloria 400 g","Por unidad","S/ 4.50"),("baguette","Pan francés","Por unidad","S/ 0.30"),("papa","Papa amarilla","Por kilo","S/ 3.50"),("canasta","Vela misionera","Por unidad","S/ 1.00")]
screen('ProductosB','Productos',f'''{cabeza}{casilla}{"".join(tarjeta(*p) for p in lista)}''',gap=11,over=barra("Productos"))
screen('ProductosVacia','Productos',f'''{cabeza}{casilla}
<div style="padding: 54px 10px 0; display: flex; flex-direction: column; align-items: center; gap: 10px; text-align: center">{im("canasta",168,"filter: drop-shadow(0 16px 16px rgba(60,50,30,0.2))")}<h2 style="margin: 8px 0 0; font-size: 21px; font-weight: 600">Todavía no tienes productos.</h2><p style="margin: 0 0 10px; font-size: 16px; color: {MUT}">Escanea el primero o escríbelo.</p>{btn("Agregar producto","ProductoNuevoB.dc.html",st="align-self: stretch")}</div>''',gap=11,over=barra("Productos"))
screen('ProductosSinInternet','Productos',f'''{cabeza}{casilla}
<div role="status" style="padding: 12px 16px; border-radius: 16px; background: linear-gradient(115deg, #cdeadf, #fbe3d2); border: 1px solid #ffffff; display: flex; align-items: center; gap: 12px; font-size: 14px; line-height: 1.45">{ic("offline",24,GRN)}<span>Sin internet. Estos son los productos guardados en tu celular.</span></div>
{"".join(tarjeta(*p) for p in lista[:6])}''',gap=11,over=barra("Productos"))

# 10b Detalle
screen('ProductoB','Detalle del producto',f'''<div style="position: relative; margin: -26px -20px 0; padding: 26px 20px 0; height: 288px; box-sizing: border-box; background: linear-gradient(170deg, rgba(255,255,255,0), rgba(255,255,255,0.55)); border-radius: 0 0 36px 36px"><div style="display: flex; justify-content: space-between">{rnd("back","Volver","ProductosB.dc.html")}{rnd("edit","Editar producto","ProductoNuevoB.dc.html")}</div><div aria-hidden="true">{im("hoja",60,"position: absolute; left: 70px; top: 70px; transform: rotate(-30deg); opacity: 0.8")}{im("hoja",60,"position: absolute; right: 66px; top: 172px; transform: rotate(50deg); opacity: 0.8")}{im("baguette",206,"position: absolute; left: 92px; top: 60px; filter: drop-shadow(0 18px 16px rgba(90,60,30,0.22))")}</div></div>
<div style="display: flex; align-items: flex-end; justify-content: space-between; gap: 10px"><div><h1 style="margin: 0; font-size: 25px; line-height: 1.25; font-weight: 700">Pan francés</h1><span style="font-size: 15px; color: {MUT}">Se vende por unidad</span></div><strong style="font-size: 30px; line-height: 1.2; font-weight: 700">S/ 0.30</strong></div>
<div style="{CARD}; padding: 20px 16px 18px; display: flex; flex-direction: column; align-items: center; gap: 8px">{bars("2413860000017",82,2.6)}<span style="font-size: 16px; letter-spacing: 2.5px">2413860000017</span><span style="font-size: 14px; color: {MUT}">Código creado por la app</span></div>''',gap=18,over=barra("Productos"))

# 11b Producto nuevo
def formulario(codigo,nombre,precio,abajo):
    boton=f'<a href="EscanearB.dc.html" aria-label="Escanear código" style="width: 48px; height: 48px; margin-right: -3px; flex: none; border-radius: 14px; background: {GB}; display: flex; align-items: center; justify-content: center">{ic("scan",23,"#ffffff")}</a>'
    return dict(body=f'''{top("Producto nuevo","ProductosB.dc.html")}
<div style="display: flex; flex-direction: column; gap: 8px">{field("Código de barras",codigo,ph="Escanea o escribe",extra=boton)}{hint("¿No tiene código? Déjalo vacío y la app crea uno.")}</div>
{field("Nombre",nombre)}
{seg(["Por unidad","Por kilo"])}
{field("Precio de venta",precio,"S/","cada uno",big=True)}''',gap=18,over=foot(abajo+btn("Guardar producto","ProductoB.dc.html")))
screen('ProductoNuevoB','Producto nuevo',**formulario("","Huevo suelto","0.70",""))
repetido=f'<div role="alert" style="padding: 12px 16px 6px; border-radius: 16px; background: #fbe0d6; color: #94280f; font-size: 15px; font-weight: 500"><span>Ese código ya es de «Leche Gloria 400 g».</span><a href="ProductoB.dc.html" style="min-height: 48px; display: flex; align-items: center; gap: 8px; color: {GRN}; font-size: 16px; font-weight: 600; text-decoration: none">Ver ese producto {ic("arrow",18,GRN,2.2)}</a></div>'
screen('ProductoRepetido','Producto nuevo',**formulario("7751271021975","Leche evaporada","4.50",repetido))
