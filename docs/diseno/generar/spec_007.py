"""Spec 007: ventas por enviar, 3 días sin internet, reloj cambiado y avisos sin señal. Por revisar por el usuario."""
from kit import *
from aprobadas import field, hint, seg
from spec_002 import pin
from spec_003 import SUAVE, aviso, circulo, fila, icono
from spec_004 import cabeza, casilla, rayo
from spec_005 import escaner, tarjeta
from spec_006 import abajo, barra, claro, dale, filas, listo, nota, saludo, suelto, sueltos, ultima, ver

def apagado(t): return f'<div aria-disabled="true" style="opacity: 0.5">{t}</div>'
def que_abre(t,icono='offline',destino='PorEnviar'): return f'<a href="{destino}.dc.html" style="padding: 12px 14px 12px 16px; border-radius: 16px; background: linear-gradient(115deg, #cdeadf, #fbe3d2); border: 1px solid #ffffff; box-sizing: border-box; color: {INK}; text-decoration: none; display: flex; align-items: center; gap: 12px; font-size: 15px; line-height: 1.45">{ic(icono,24,GRN)}<span style="flex: 1">{t}</span>{ic("next",20,INK)}</a>'
def roja_que_abre(t): return f'<a href="PorEnviar.dc.html" style="padding: 12px 14px 12px 16px; border-radius: 16px; background: #fbe0d6; color: #94280f; box-sizing: border-box; text-decoration: none; display: flex; align-items: center; gap: 12px; font-size: 15px; line-height: 1.45; font-weight: 500"><span style="flex: 1">{t}</span>{ic("next",20,"#94280f")}</a>'

# 24 Ventas por enviar
def lineas(*l): return f'<div style="padding-top: 10px; border-top: 1px solid rgba(21,51,43,0.1); display: flex; flex-direction: column; gap: 6px">'+''.join(f'<div style="display: flex; justify-content: space-between; gap: 10px; font-size: 15px"><span>{a}</span><span style="white-space: nowrap">{b}</span></div>' for a,b in l)+'</div>'
def venta(cuando,cuanto,abierta='',debajo='',boton=True):
    flecha=f'<span aria-hidden="true" style="display: flex; transform: rotate({-90 if abierta else 90}deg)">{ic("next",20,MUT)}</span>' if boton else ''
    cabeza=f'<span style="flex: 1; min-width: 0"><strong style="display: block; font-size: 16px; line-height: 1.35; font-weight: 600">{cuanto}</strong><span style="font-size: 14px; color: {MUT}">{cuando}</span></span>{flecha}'
    return f'<div style="{CARD}; padding: 12px 16px; display: flex; flex-direction: column; gap: 10px"><div style="display: flex; align-items: center; gap: 10px">{cabeza}</div>{abierta}{debajo}</div>'
def faltan(cuantas,suma,debajo=''): return f'''<section style="{SUAVE}; border-radius: 24px; padding: 18px; display: flex; flex-direction: column; gap: 12px"><div style="display: flex; align-items: center; gap: 12px">{circulo("save")}<div><h2 style="margin: 0; font-size: 18px; line-height: 1.35; font-weight: 600">{cuantas}</h2><strong style="font-size: 26px; line-height: 1.2; font-weight: 700">{suma}</strong></div></div>{hint("Están guardadas en tu celular. Se envían solas cuando hay internet y la app está abierta.",INK)}{btn("Enviar ahora","PorEnviar.dc.html")}{debajo}</section>'''
no_borres=f'<div style="padding: 0 6px">{hint("No borres la app ni sus datos: estas ventas se perderían.")}</div>'
volver=top("Ventas por enviar","InicioC.dc.html")
corto=lambda t: ghost(t,'PorEnviar.dc.html',st='min-height: 52px; padding: 8px 4px; border-radius: 26px; background: #d6eee4; border-color: #d6eee4; font-size: 15px; white-space: nowrap')
par=lambda a,b: f'<div style="display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px">{a}{b}</div>'
no_entro=f'''<section style="border-radius: 24px; background: #fbe0d6; padding: 16px; display: flex; flex-direction: column; gap: 12px"><div role="alert" style="padding: 0 2px; color: #94280f"><strong style="display: block; font-size: 17px; line-height: 1.4; font-weight: 600">1 venta de S/&nbsp;12.00 no entró a tus cuentas</strong><span style="font-size: 15px">Anótala en tu cuaderno.</span></div>
<div style="border-radius: 18px; background: rgba(255,255,255,0.88); padding: 14px 16px; display: flex; flex-direction: column; gap: 10px"><div><strong style="display: block; font-size: 16px; line-height: 1.35; font-weight: 600">S/ 12.00 · Efectivo</strong><span style="font-size: 14px; color: {MUT}">hoy, 9:15 a. m. · 2 productos</span></div>{lineas(("3 × Gaseosa 500 ml","S/ 9.00"),("2 × Bolsa de hielo","S/ 3.00"))}{hint("No encontramos ese producto en tu bodega.","#94280f")}{par(corto("Probar otra vez"),corto("Ya la anoté"))}</div></section>'''
screen('PorEnviar','Ventas por enviar',f'''{volver}{no_entro}{faltan("Faltan enviar 3 ventas","S/ 45.50")}{venta("hoy, 10:42 a. m. · 3 productos","S/ 17.00 · Yape / Plin")}''',gap=14)
screen('PorEnviarAbierta','Ventas por enviar',f'''{volver}{faltan("Faltan enviar 3 ventas","S/ 45.50",hint("Todavía no hay conexión. Prende los datos o acércate a un wifi.",INK))}
{venta("ayer, 6:40 p. m. · 2 productos","S/ 17.00 · Yape / Plin",lineas(("1 × Leche Gloria 400 g","S/ 4.50"),("5 × Detergente chico","S/ 12.50")),hint("El servidor todavía no pudo recibirla. La app sigue probando.",INK))}
{venta("hoy, 10:42 a. m. · 1 producto","S/ 4.50 · Efectivo")}{venta("hoy, 10:50 a. m. · 4 productos","S/ 24.00 · Tarjeta")}{no_borres}''',gap=12)
screen('PorEnviarVacia','Ventas por enviar',f'''{volver}<div style="padding: 70px 10px 60px; display: flex; flex-direction: column; align-items: center; gap: 18px; text-align: center"><div style="width: 112px; height: 112px; border-radius: 50%; background: rgba(255,255,255,0.6); display: flex; align-items: center; justify-content: center"><div style="width: 80px; height: 80px; border-radius: 50%; background: {GB}; display: flex; align-items: center; justify-content: center">{ic("check",42,"#ffffff",2.8)}</div></div><p role="status" style="margin: 0; font-size: 20px; line-height: 1.4; font-weight: 600">No falta enviar ninguna venta.</p></div>
{h2("Anotadas aparte",f'<span style="font-size: 14px; color: {MUT}">1 venta · S/ 12.00</span>')}{venta("20 de diciembre, 9:15 a. m. · 2 productos","S/ 12.00 · Efectivo")}''',gap=14)

# 02c Inicio
buscar=search("Buscar por nombre o código")
sin_codigo=h2("Sin código de barras",f'<span style="font-size: 14px; color: {MUT}">Toca para agregar</span>')
def cuadricula(n): return f'<div style="display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 16px 8px">{"".join(suelto(*p) for p in sueltos[:n])}</div>'
screen('InicioC','Inicio',f'''{saludo}{que_abre("Sin internet. Puedes seguir vendiendo.<br><strong style='font-weight: 600'>Faltan enviar 3 ventas.</strong>")}{buscar}{ultima}{sin_codigo}{cuadricula(4)}''',gap=16,over=foot(ver,74)+barra("Inicio"))
screen('InicioDosDias','Inicio',f'''{saludo}{que_abre("Llevas 2 días sin internet. Tienes hasta mañana, 4:15 p. m., para conectarte. Después no podrás empezar otra venta.")}{roja_que_abre("1 venta de S/&nbsp;12.00 no entró a tus cuentas. Toca para verla.")}{buscar}{ultima}{sin_codigo}{cuadricula(4)}''',gap=14,over=barra("Inicio"))
def freno(imagen,titulo,texto,*botones): return f'''<section style="{CARD}; border-radius: 26px; padding: 24px 20px 20px; display: flex; flex-direction: column; gap: 12px"><div style="display: flex; justify-content: center">{im(imagen,104,"filter: drop-shadow(0 12px 12px rgba(60,50,30,0.2))")}</div><div role="status" style="text-align: center; display: flex; flex-direction: column; gap: 8px"><h2 style="margin: 0; font-size: 21px; line-height: 1.35; font-weight: 700">{titulo}</h2><p style="margin: 0; font-size: 16px; line-height: 1.5; text-wrap: balance">{texto}</p><p style="margin: 0 0 4px; font-size: 14px; line-height: 1.5; color: {MUT}; text-wrap: balance">Según tu celular, hoy es 24 de diciembre de 2026, 4:15 p. m.</p></div>{"".join(botones)}</section>'''
probar=btn("Probar de nuevo","InicioC.dc.html")
dias=freno("celular","Conéctate para seguir vendiendo","Llevas 3 días sin internet. Tus ventas están guardadas en tu celular.",probar)
pendientes=que_abre("<strong style='font-weight: 600'>Faltan enviar 120 ventas</strong>","save")
hueco=lambda n: f'<div style="height: {n}px"></div>'
screen('InicioTresDias','Inicio',f'''{saludo}{hueco(28)}{dias}{pendientes}''',gap=16,over=barra("Inicio"))
screen('InicioReloj','Inicio',f'''{saludo}{hueco(6)}{freno("celular","La hora de tu celular cambió","Está más atrasada que antes. Ponla bien, o conéctate a internet, para seguir vendiendo. Tus ventas están guardadas.",btn("Arreglar la hora","InicioC.dc.html"),claro("Probar de nuevo","InicioC.dc.html"))}{pendientes}''',gap=16,over=barra("Inicio"))

# 03e Escanear, 08c Venta lista, 09e Productos
screen('EscanearTresDias','Escanear',f'''{top("Escanear","InicioC.dc.html")}{hueco(28)}{dias}{pendientes}''',gap=16)
screen('ListoC','Venta lista',listo+dale("S/ 5.00")+filas(("3 productos","S/ 15.00"),("Pagó en efectivo","S/ 20.00"),("Hora","10:42 a. m."))+nota("Guardada en tu celular. Se enviará sola cuando haya internet y la app esté abierta.","offline"),gap=16,over=foot(abajo))
screen('ProductosE','Productos',cabeza+nota("Sin internet. Precios y stock de ayer, 6:40 p. m.","offline")+casilla+tarjeta("arroz","Arroz Costeño 1 kg","Agotado","S/ 5.60",RED)+tarjeta("galleta","Galletas Soda x 6","Quedan 15","S/ 3.50")+tarjeta("gaseosa","Gaseosa 500 ml","Quedan 12","S/ 3.00")+tarjeta("leche","Leche Gloria 400 g","Quedan 24","S/ 4.50")+tarjeta("baguette","Pan francés","Quedan 46","S/ 0.30")+tarjeta("papa","Papa amarilla","Quedan 2.5 kg","S/ 3.50"),gap=11,over=barra("Productos"))

# 11d Producto nuevo, 18c Ajustes, 22b Cambiar mi PIN: lo dicen arriba, antes de llenar nada
necesita=lambda t: nota(t,"offline")
screen('ProductoNuevoD','Producto nuevo',f'''{top("Producto nuevo","ProductosE.dc.html")}{necesita("Necesitas internet para guardar.")}
<div style="display: flex; flex-direction: column; gap: 6px">{field("Código de barras","",ph="Escanea o escribe",extra=escaner)}{hint("¿No tiene código? Déjalo vacío y la app crea uno.")}</div>
{field("Nombre","")}{seg(["Por unidad","Por kilo"],0)}<div style="display: flex; gap: 12px">{field("Precio de venta","","S/")}{field("Te costó","","S/")}</div>
{field("¿Cuántos tienes ahora?","",post="unidades")}''',gap=15,over=foot(apagado(btn("Guardar producto","ProductoD.dc.html"))))
bodega=fila(pic("tienda",44,30),"Bodega Rosita","Nombre de tu bodega")
clave=fila(icono("lock"),"Cambiar mi PIN","Te pedirá el PIN de ahora",True,"CambiarPinB.dc.html")
salir=lambda t: fila(icono("exit"),"Salir",t,False,"MainB.dc.html")
pantalla=f'<div style="padding: 0 6px">{hint("La app se abre sin pedir tu PIN. Ponle clave a la pantalla de tu celular.")}</div>'
nube=f'<a href="PorEnviar.dc.html" style="{SUAVE}; border-radius: 24px; padding: 18px; color: {INK}; text-decoration: none; display: flex; flex-direction: column; gap: 12px"><div style="display: flex; align-items: center; gap: 12px">{circulo("save")}<h2 style="flex: 1; margin: 0; font-size: 18px; line-height: 1.35; font-weight: 600">Faltan enviar 3 ventas</h2>{ic("next",20,INK)}</div>{hint("Lo demás ya está guardado en internet. No borres la app ni sus datos hasta que se envíen.",INK)}</a>'
no_entraron=fila(icono("edit"),"Ventas que no entraron a tus cuentas","1 venta · S/ 12.00",True,"PorEnviar.dc.html")
screen('AjustesC','Ajustes',f'''{top("Ajustes","InicioC.dc.html")}{nube}<div style="{CARD}; padding: 6px 12px">{bodega}{no_entraron}{clave}{apagado(salir("Necesitas internet para salir"))}</div>{pantalla}''',gap=14)
screen('CambiarPinB','Cambiar mi PIN',f'''{top("Cambiar mi PIN","AjustesC.dc.html")}{necesita("Necesitas internet para cambiar tu PIN.")}{pin(0,"Tu PIN de ahora","")}{pin(-1,"Tu PIN nuevo",hint("No uses 123456, tu número ni números repetidos."))}{pin(-1,"Repite tu PIN nuevo","")}''',gap=18,over=foot(apagado(btn("Cambiar mi PIN","AjustesC.dc.html"))))
