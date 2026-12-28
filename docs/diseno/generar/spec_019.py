"""Spec 019: fotos de los productos. Por revisar por el usuario. Textos: `valores.md`. Una «foto» es un dibujo de `iconos/` que llena un cuadro de color liso, de borde a borde: así se nota distinta del dibujo de siempre, que va suelto o en un marco claro."""
from kit import *
from aprobadas import corner, field, hint, seg
from spec_003 import aviso
from spec_004 import casilla, etiqueta, rayo
from spec_005 import acciones, codigo, cuadro, cuadros, escaner
from spec_006 import arriba as arriba_escanear, camara_vendiendo, en_venta, entro, gaseosa as v_gaseosa, leche as v_leche, pan as v_pan, ver
from spec_007 import apagado
from spec_009 import rojo_texto
from spec_014 import fijo
from spec_015 import buscar, cuadricula, hoy_vendiste, lo_mas, sin_codigo
from spec_017 import barra, filtros, pila, saludo
from spec_018 import DE_AFUERA, cabeza, con_boton, con_etiqueta, grande, leche as leche_detalle, llego, nombre_de, t
from spec_028 import giro

FONDOS={"leche":"#b9794a","arroz":"#5c7d94","galleta":"#7fa9bb","gaseosa":"#d9a93c","jugo":"#a8756b","queso":"#5f8570","huevo":"#7c8fb0","baguette":"#58788a"}
def foto(n,lado,radio=16,st='',sombra=True): return f'<span style="width: {lado}px; height: {lado}px; flex: none; border-radius: {radio}px; overflow: hidden; background: {FONDOS[n]}; display: flex; align-items: center; justify-content: center; {st}">{im(n,round(lado*0.86),"filter: drop-shadow(0 3px 3px rgba(20,20,20,0.35))" if sombra else "")}</span>'
# La foto mide lo mismo que el dibujo que reemplaza: el nombre de al lado no se mueve
def con_foto(html,n,caja,dibujo,radio=16):
    antes=pic(n,caja,dibujo) if dibujo else im(n,caja)
    assert antes in html,n
    return html.replace(antes,foto(n,caja,radio))

# 11g Producto nuevo: la caja de P11, arriba
tomar=f'<a href="Foto.dc.html" style="{CARD}; min-height: 104px; border: 1.5px dashed {GRN}; color: {GRN}; font-size: 15px; font-weight: 600; text-decoration: none; display: flex; align-items: center; justify-content: center; gap: 12px">{ic("cam",28,GRN)}Tomar foto (opcional)</a>'
elegida=f'<div style="display: flex; align-items: center; gap: 14px"><span role="img" aria-label="Foto del producto" style="flex: none; display: flex">{foto("leche",104,20)}</span><div style="flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 8px">{ghost("Cambiar foto","Foto.dc.html","cam","min-height: 48px; padding: 4px 12px; border-radius: 24px")}{rojo_texto("Quitar foto","ProductoNuevoG.dc.html")}</div></div>'
def formulario(clave,caja,cod='',nombre='',debajo='',precio='',costo='',cuantos='',pie='',tam=(W,H),gap=16,dueno=True):
    guardar=btn("Guardar producto","ProductoG.dc.html")
    casillas=pila(field("Código de barras",cod,ph="Escanea o escribe",extra=escaner),hint("¿No tiene código? Déjalo vacío y la app crea uno."))+(nombre_de(debajo,nombre) if debajo else field("Nombre",nombre))+grande(seg(["Por unidad","Por kilo"]))+pila(f'<div style="display: flex; gap: 12px">{field("Precio de venta",precio,"S/")}{field("Te costó",costo,"S/") if dueno else ""}</div>',*([hint("Ganas S/ 0.30 por unidad.",GRN)] if costo else []))+pila(field("¿Cuántos tienes ahora?",cuantos,post="unidades"),hint("Si no lo sabes, déjalo vacío y cuéntalo después. Si no queda nada, escribe 0."))
    screen(clave,'Producto nuevo',cabeza("Producto nuevo","ProductosH.dc.html")+caja+casillas,gap=gap,over=fijo(guardar,pie,14 if tam==CHICO else 20),tam=tam)
LLENO=dict(cod=DE_AFUERA,nombre="Leche evaporada Vaquita 400 g",debajo=llego)
formulario('ProductoNuevoG',tomar)
formulario('ProductoNuevoGChico',tomar,tam=CHICO)
formulario('ProductoNuevoFoto',elegida,**LLENO)
formulario('ProductoNuevoFotoChico',elegida,**LLENO,tam=CHICO,gap=12)
formulario('ProductoNuevoFaltaFoto',elegida,**LLENO,precio="4.50",costo="4.20",cuantos="24",pie=aviso("Tu producto ya está guardado, pero la foto no. Toca «Guardar producto» otra vez."),tam=CHICO,gap=12)

# 38 Foto. El cuadro es lo que queda: lo de afuera se ve más oscuro
def camara(alto,medio,color): return f'<div style="position: relative; height: {alto}px; border-radius: 28px; overflow: hidden; background: {color}; box-shadow: 0 12px 28px rgba(20,60,48,0.25); display: flex; align-items: center; justify-content: center">{medio}</div>'
def encuadre(alto,lado):
    y=(alto-lado-44)//2+6
    puntas="".join(corner(f"{v}: 0; {h}: 0; border: solid #ffffff; border-width: {'4px' if v=='top' else 0} {'4px' if h=='right' else 0} {'4px' if v=='bottom' else 0} {'4px' if h=='left' else 0}; border-{v}-{h}-radius: 14px") for v in ("top","bottom") for h in ("left","right"))
    return camara(alto,f'{im("leche",round(lado*0.86),f"position: absolute; left: 50%; top: {y+round(lado*0.07)}px; transform: translateX(-50%); filter: drop-shadow(0 14px 12px rgba(20,20,20,0.35))")}<div aria-hidden="true" style="position: absolute; left: 50%; top: {y}px; width: {lado}px; height: {lado}px; transform: translateX(-50%); border-radius: 14px; box-shadow: 0 0 0 600px rgba(12,34,27,0.66)">{puntas}</div><p style="position: absolute; left: 12px; right: 12px; bottom: 14px; margin: 0; text-align: center; color: #ffffff; font-size: 15px; font-weight: 500">Pon el producto dentro del cuadro</p>',FONDOS["leche"])
cab=lambda luz=True: grande(top("Foto del producto","ProductoNuevoG.dc.html",rayo if luz else ''))
privada=f'<div style="text-align: center">{hint("Solo la ve tu bodega.")}</div>'
galeria=ghost("Elegir de tu galería","ProductoNuevoFoto.dc.html","galeria")
disparar=btn("Tomar foto","FotoPreparando.dc.html",False,icon="cam")
def pantalla_foto(clave,cam,botones,luz=True,tam=(W,H),gap=16): screen(clave,'Foto del producto',cab(luz)+cam+privada,gap=gap,over=foot(botones),tam=tam)
pantalla_foto('Foto',encuadre(530,290),disparar+galeria)
pantalla_foto('FotoChico',encuadre(352,264),disparar+galeria,tam=CHICO,gap=12)
permiso=f'<div style="padding: 0 34px; display: flex; flex-direction: column; align-items: center; gap: 18px; text-align: center; color: #ffffff"><span style="width: 74px; height: 74px; border-radius: 50%; background: rgba(255,255,255,0.16); display: flex; align-items: center; justify-content: center">{ic("cam",36,"#ffffff")}</span><p style="margin: 0; font-size: 18px; line-height: 1.45; font-weight: 500">Para tomar la foto, permite usar la cámara.</p><a href="Foto.dc.html" style="min-height: 52px; box-sizing: border-box; padding: 0 26px; border-radius: 26px; background: #ffffff; color: {GRN}; font-size: 16px; font-weight: 600; text-decoration: none; display: flex; align-items: center">Permitir cámara</a></div>'
pantalla_foto('FotoSinPermiso',camara(530,permiso,'radial-gradient(circle at 30% 20%, #5b8778, #21463b 70%, #16332b)'),galeria,luz=False)
preparando=f'<div style="display: flex; flex-direction: column; align-items: center; gap: 24px">{foto("leche",240,20,"opacity: 0.55")}<p role="status" style="margin: 0; display: flex; align-items: center; gap: 12px; color: #ffffff; font-size: 18px; font-weight: 500">{giro.replace(GRN,"#ffffff").replace("20","24")}Preparando la foto…</p></div>'
pantalla_foto('FotoPreparando',camara(530,preparando,'#16332b'),apagado(disparar)+apagado(galeria),luz=False)

# 10g Detalle: la foto donde iba el dibujo, sin hojas
i=leche_detalle.index('<div aria-hidden="true">'); j=leche_detalle.index('</div></div>',i)
detalle=leche_detalle[:i]+f'<div role="img" aria-label="Foto del producto" style="position: absolute; left: 97px; top: 34px">{foto("leche",196,24)}'+leche_detalle[j:]
imprimible=con_boton(codigo("7751271021975","Código de fábrica"))
screen('ProductoG','Detalle del producto',detalle+cuadros(cuadro("24","en stock"),cuadro("S/ 4.20","te cuesta"),cuadro("S/ 0.30","ganas c/u",GRN))+acciones()+imprimible,gap=12,over=barra("Productos"))

# 09h Productos · 02k Inicio · 03g Escanear: con foto y con dibujo
u=lambda n,*a: con_foto(t(n,*a),n,56,42).replace('ProductoF.dc','ProductoG.dc')
screen('ProductosH','Productos',con_etiqueta.replace('ProductoNuevoF.dc','ProductoNuevoG.dc')+casilla+filtros(0)+u("arroz","Arroz Costeño 1 kg","Agotado","S/ 5.60",RED)+t("lata","Atún","Quedan 10","S/ 5.50")+u("galleta","Galletas Soda x 6","Solo quedan 15","S/ 3.50",RED)+u("gaseosa","Gaseosa 500 ml","Solo quedan 2","S/ 3.00",RED)+t("huevo","Huevo","Sin contar","S/ 0.60")+u("jugo","Jugo de manzana 1 L","Quedan 6","S/ 4.80")+u("leche","Leche Gloria 400 g","Quedan 24","S/ 4.50"),gap=12,over=barra("Productos"))
sueltos=cuadricula()
for n in ("galleta","baguette","queso"): sueltos=con_foto(sueltos,n,64,46)
# De 44 y no de 50: a 360 de ancho, una foto de 50 toca el «+»
mas=lo_mas
for n in ("queso","leche","papa"): mas=mas.replace(im(n,50),im(n,44))
for n in ("queso","leche"): mas=con_foto(mas,n,44,0,12)
screen('InicioK','Inicio',saludo(4)+buscar+hoy_vendiste()+sin_codigo+sueltos+mas,gap=12,over=barra("Inicio"))
# Lo de «En esta venta» sigue con su dibujo, como en «Venta actual»
entrada=con_foto(entro("leche","Leche Gloria 400 g","S/ 4.50 · quedan 24",1),"leche",56,43).replace('ProductoD.dc','ProductoG.dc')
screen('EscanearG','Escanear',grande(arriba_escanear()+camara_vendiendo(etiqueta("7751271021975"))+entrada)+en_venta("3 productos",v_leche,v_gaseosa,v_pan),gap=12,over=foot(ver))
