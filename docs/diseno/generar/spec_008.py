"""Spec 008: la hoja por kilo o monto, otro monto, y cómo se ven en la venta. Por revisar por el usuario."""
from kit import *
from aprobadas import seg, sheet
from spec_003 import aviso
from spec_004 import etiqueta
from spec_006 import arriba, bajo, barra, camara_vendiendo, en_venta, entro, gaseosa, leche, linea, pan, saludo, suelto, ultima, vaciar, vendido

# 02d Inicio: por kilo junto a los demás, y «Otro monto» siempre al final
otro=f'<button type="button" aria-label="Agregar otro monto" style="border: 0; padding: 0; background: transparent; font: inherit; color: {INK}; display: flex; flex-direction: column; align-items: center; gap: 5px"><span style="width: 64px; height: 64px; box-sizing: border-box; border-radius: 16px; border: 1.5px dashed {GRN}; display: flex; align-items: center; justify-content: center">{ic("plus",24,GRN,2.2)}</span><span style="font-size: 14px; line-height: 1.25; font-weight: 500">Otro monto</span></button>'
sueltos=[("bolsa","Bolsa chica","S/ 0.20"),("galleta","Galleta suelta","S/ 0.50"),("huevo","Huevo","S/ 0.70"),("jabon","Jabón cortado","S/ 1.20"),("baguette","Pan francés","S/ 0.30",5),("papa","Papa amarilla","S/ 3.50 el kilo",1),("queso","Queso fresco","S/ 22.00 el kilo")]
inicio=f'''{saludo}{search("Buscar por nombre o código")}{ultima}
{h2("Sin código de barras",f'<span style="font-size: 14px; color: {MUT}">Toca para agregar</span>')}
<div style="display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 16px 8px">{"".join(suelto(*p) for p in sueltos)}{otro}</div>'''
ver=btn("Ver venta · S/ 17.00","VentaC.dc.html")
screen('InicioD','Inicio',inicio,gap=16,over=foot(ver,74)+barra("Inicio"))

# 04b Por kilo o monto · 04c Otro monto
def boton(t,on,ancho='1 1 0'): return f'<button type="button" aria-pressed="{"true" if on else "false"}" style="flex: {ancho}; min-height: 48px; padding: 0 6px; border-radius: 24px; border: 1px solid #ffffff; background: {GB if on else "rgba(255,255,255,0.82)"}; color: {"#ffffff" if on else INK}; font: inherit; font-size: 15px; font-weight: 600; white-space: nowrap">{t}</button>'
def atajos(*filas): return '<div style="display: flex; flex-direction: column; gap: 8px">'+''.join('<div style="display: flex; gap: 8px">'+''.join(boton(t,t in elegidos) for t in fila)+'</div>' for fila,elegidos in filas)+'</div>'
soles=lambda elegido: atajos((["S/ 1","S/ 2","S/ 3","S/ 5","S/ 10"],[elegido]))
pesos=lambda *elegidos: atajos((["100 g","¼ kilo","½ kilo","¾ kilo"],elegidos),(["1 kilo","2 kilos","3 kilos","5 kilos"],elegidos))
def cifra(pregunta,valor,lado='',debajo=''):
    return f'<div style="{CARD}; padding: 16px 18px; display: flex; flex-direction: column; align-items: center; gap: 4px"><span style="font-size: 15px; color: {MUT}">{pregunta}</span><span style="display: flex; align-items: baseline; gap: 10px"><strong style="font-size: 46px; line-height: 1.2; font-weight: 700; border-bottom: 1.5px dashed #8fa59b">{valor}</strong>{f"""<span style="font-size: 20px; color: {MUT}">{lado}</span>""" if lado else ""}</span>{debajo}</div>'
sale=lambda t: f'<span role="status" style="padding-top: 4px; font-size: 17px; line-height: 1.4; font-weight: 600; text-align: center; color: {GRN}">{t}</span>'
def hoja(imagen,titulo,detalle,*dentro): return sheet(f'<div style="display: flex; align-items: center; gap: 14px">{imagen}<div style="flex: 1; min-width: 0"><h2 style="margin: 0; font-size: 21px; line-height: 1.3; font-weight: 600">{titulo}</h2><span style="display: block; font-size: 15px; line-height: 1.4; color: {MUT}">{detalle}</span></div>{rnd("close","Cerrar","InicioD.dc.html")}</div>{"".join(dentro)}')
def papa(lado,*dentro): return hoja(pic("papa",60,46),"Papa amarilla","S/ 3.50 el kilo · quedan 2.5 kg",seg(["Por peso","Por monto"],lado),*dentro)
agregar=btn("Agregar a la venta","VentaC.dc.html")
fondo=dict(body=inicio,gap=16)
def con_hoja(clave,h,titulo='Por kilo o monto'): screen(clave,titulo,**fondo,over=h)
con_hoja('PorMonto',papa(1,cifra("¿Cuántos soles quiere?","S/ 2.00",debajo=sale("Pesa 0.571 kg")),soles("S/ 2"),agregar))
con_hoja('PorPeso',papa(0,cifra("¿Cuánto pesa?","1.25","kilos",sale("1 kilo y 250 gramos · S/ 4.38")),pesos("1 kilo","¼ kilo"),agregar))
duda=f'<strong role="status" style="padding: 6px 0 8px; font-size: 17px; font-weight: 600">¿677 gramos o 677 kilos?</strong><div style="align-self: stretch; display: flex; flex-direction: column; gap: 8px">'+''.join(f'<button type="button" aria-pressed="false" style="min-height: 48px; border: 0; border-radius: 24px; background: #d6eee4; color: {GRN}; font: inherit; font-size: 16px; font-weight: 600">{t}</button>' for t in ("677 gramos · S/ 2.37","677 kilos · S/ 2369.50"))+'</div>'
con_hoja('PorPesoDuda',papa(0,cifra("¿Cuánto pesa?","677","",duda),pesos(),agregar))
con_hoja('PorPesoAviso',papa(0,cifra("¿Cuánto pesa?","0.001","kilos",sale("1 gramo · S/ 0.00")),pesos(),aviso("Con ese peso saldría S/ 0.00. Pesa un poco más, o véndelo por monto."),agregar))
con_hoja('OtroMonto',hoja(f'<span style="width: 60px; height: 60px; flex: none; border-radius: 16px; background: linear-gradient(145deg, #ffffff, #f6ebe0); display: flex; align-items: center; justify-content: center">{im("monedas",44)}</span>',"Otro monto","Para cobrar algo que no está en tu lista. No cambia el stock.",cifra("¿Cuánto vas a cobrar?","S/ 1.50"),soles(""),agregar),'Otro monto')

# 03f Escanear
verde=entro("papa","Papa amarilla","0.571 kg · S/ 3.50 el kilo",0).replace("Van 0","Va S/ 2.00").replace("Quitar uno","Quitar")
screen('EscanearF','Escanear',arriba()+camara_vendiendo(etiqueta("2413860000055"))+verde+en_venta("4 productos",vendido("papa","Papa amarilla","0.571 kg · S/ 3.50 el kilo","S/ 2.00"),leche,gaseosa,pan),gap=12,over=foot(ver))

# 05c Venta actual
# El precio del kilo no se parte.
junto=lambda t: ' · '.join(f'<span style="white-space: nowrap">{x}</span>' for x in t.split(' · '))
def pesada(imagen,nombre,detalle,importe,debajo=''):
    cambiar=f'<button type="button" aria-label="Cambiar {nombre}, {detalle}" style="min-height: 48px; padding: 0 12px; border: 0; border-radius: 24px; background: #d6eee4; color: {GRN}; font: inherit; font-size: 15px; font-weight: 600">Cambiar</button><button type="button" aria-label="Quitar {nombre}" style="width: 44px; height: 48px; border: 0; padding: 0; background: transparent; display: flex; align-items: center; justify-content: center">{ic("trash",19,RED,2.2)}</button>'
    return f'<div style="{CARD}; padding: 9px 4px 9px 9px; display: flex; flex-direction: column; gap: 8px"><div style="display: flex; align-items: center; gap: 12px">{imagen}<div style="flex: 1; min-width: 0"><strong style="display: block; font-size: 15px; font-weight: 600; line-height: 1.3">{nombre}</strong><span style="display: block; font-size: 14px; line-height: 1.35; color: {MUT}">{junto(detalle)}</span><strong style="display: block; font-size: 16px; font-weight: 600">{importe}</strong></div><div style="display: flex; align-items: center">{cambiar}</div></div>{debajo}</div>'
monedas=f'<span style="width: 60px; height: 60px; flex: none; border-radius: 16px; background: linear-gradient(145deg, #ffffff, #f6ebe0); display: flex; align-items: center; justify-content: center">{im("monedas",44)}</span>'
total=f'<div style="{CARD}; padding: 14px 18px; display: flex; align-items: center; justify-content: space-between"><span style="font-size: 16px; font-weight: 500">Total</span><strong style="font-size: 30px; line-height: 1.2; font-weight: 700">S/ 17.38</strong></div>'
cuerpo=top("Venta actual","EscanearF.dc.html",vaciar)+linea("leche","Leche Gloria 400 g","S/ 4.50 c/u","S/ 4.50",1)+pesada(pic("papa",60,46),"Papa amarilla","2 kg · S/ 3.50 el kilo","S/ 7.00")+pesada(pic("papa",60,46),"Papa amarilla","1.25 kg · S/ 3.50 el kilo","S/ 4.38",bajo("La app dice que quedan 2.5 kg. Puedes venderlo igual."))+pesada(monedas,"Otro monto","Sin producto","S/ 1.50")+ghost("Agregar otro producto","InicioD.dc.html","plus")
screen('VentaC','Venta actual',cuerpo,gap=11,over=foot(total+btn("Cobrar","CobrarB.dc.html")))
cambio=papa(0,cifra("¿Cuánto pesa?","1.25","kilos",sale("1 kilo y 250 gramos · S/ 4.38")),pesos("1 kilo","¼ kilo"),btn("Guardar cambio","VentaC.dc.html"))
screen('PorPesoCambiar','Por kilo o monto',cuerpo,gap=11,over=cambio)
