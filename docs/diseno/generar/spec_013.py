"""Spec 013: los celulares con tu cuenta y el tope del plan. Por revisar por el usuario. Vistas el 23 de diciembre."""
from kit import *
from aprobadas import field, hint
from spec_002 import link, pin
from spec_003 import aviso, fila, icono
from spec_006 import claro
from spec_007 import apagado, bodega, necesita, pantalla, salir
from spec_009 import vacio
from spec_028 import guardados

# 18e Ajustes: la fila va después de «Cambiar mi PIN»
def ajustes(clave,celulares,al_salir):
    clave_=fila(icono("lock"),"Cambiar mi PIN","Te pedirá el PIN de ahora",True,"CambiarPin.dc.html")
    tiquetera=fila(icono("print"),"Tiquetera","Impresora 58 · papel angosto",True,"Tiquetera.dc.html")
    screen(clave,'Ajustes',f'{top("Ajustes","InicioB.dc.html")}{guardados}<div style="{CARD}; padding: 6px 12px">{bodega}{tiquetera}{clave_}{celulares}{al_salir}</div>{pantalla}',gap=14)
fila_cel=lambda t: fila(icono("phone"),"Celulares con tu cuenta",t,True,"Celulares.dc.html")
ajustes('AjustesE',fila_cel("Mira cuáles están abiertos"),salir("Para volver necesitas tu celular y tu PIN"))
ajustes('AjustesESinInternet',apagado(fila_cel("Necesita internet")),apagado(salir("Necesitas internet para salir")))

parejo=lambda t: f'<span style="display: block; text-wrap: balance">{t}</span>'

# 32 Celulares con tu cuenta
SAMSUNG=("Samsung SM-A145M","hoy, 10:42 a. m.","el 24 de noviembre")
REDMI=("Redmi 23053RN02A","ayer, 6:15 p. m.","el 2 de diciembre")
MOTO=("Motorola moto g54","ayer, 1:30 p. m.","ayer")
OPPO=("OPPO A17","ayer, 9:05 a. m.","el 15 de diciembre")
SIN=("Celular sin nombre","el 20 de diciembre, 4:40 p. m.","el 8 de noviembre")
RAYA='border-top: 1px solid rgba(21,51,43,0.1)'
# En 360 de ancho el icono va sin su marco: así las fechas caben en un renglón
suelto=f'<span style="width: 24px; flex: none; display: flex">{ic("phone",24,GRN)}</span>'
dibujo=f'<span style="width: 38px; height: 38px; flex: none; border-radius: 12px; background: linear-gradient(145deg, #ffffff, #f6ebe0); display: flex; align-items: center; justify-content: center">{ic("phone",21,GRN)}</span>'
def textos(nombre,debajo,color=MUT): return f'<span style="flex: 1; min-width: 0"><strong style="display: block; font-size: 16px; line-height: 1.3; font-weight: 600; overflow-wrap: anywhere">{nombre}</strong>'+''.join(f'<span style="display: block; font-size: 14px; line-height: 1.35; color: {color}">{t}</span>' for t in debajo)+'</span>'
# La hora no se parte: «4:40 p. m.» va entera
usado=lambda c: ("Se usó "+re.sub(r"(\d:\d\d) ([ap])\. m\.",r"\1&nbsp;\2.&nbsp;m.",c[1]),f"Entró {c[2]}")
def renglon(dentro,i,alto): return f'<div style="{RAYA+"; " if i else ""}min-height: 62px; box-sizing: border-box; padding: {alto}px 0; display: flex; align-items: center; gap: 10px">{dentro}</div>'
def cerrar(nombre): return f'<button type="button" aria-label="Cerrar {nombre}" style="flex: none; min-height: 48px; padding: 0 13px; border-radius: 24px; border: 1.5px solid {RED}; background: #ffffff; color: {RED}; font: inherit; font-size: 15px; font-weight: 600">Cerrar</button>'
def lista(otros,alto=10,boton=cerrar,dibujo=dibujo):
    este=textos(SAMSUNG[0],(f'<strong style="font-weight: 600">Este celular</strong>',),GRN)
    return f'<div style="{CARD}; padding: 2px 12px">{renglon(dibujo+este,0,alto)}{"".join(renglon(dibujo+textos(c[0],usado(c))+boton(c[0]),1,alto) for c in otros)}</div>'
def cuantos(t,luego=''): return f'<p style="margin: 0; padding: 0 6px; font-size: 15px; line-height: 1.45"><strong style="font-weight: 600">{t}</strong>{f"<br>{luego}" if luego else ""}</p>'
# El título es largo: sin el hueco de la derecha y un punto menos, cabe en un renglón también en 360
cabeza=top("Celulares con tu cuenta","AjustesE.dc.html",'<span style="width: 6px"></span>').replace('font-size: 20px','font-size: 19px')
def celulares(clave,cuerpo,gap=14,over='',tam=(W,H)): screen(clave,'Celulares con tu cuenta',cabeza+cuerpo,gap=gap,over=over,tam=tam)
tres=cuantos("3 de 5 celulares abiertos")+lista((REDMI,MOTO))
llena=cuantos("5 de 5 celulares abiertos","Para entrar en otro, cierra uno.")
todos=(REDMI,MOTO,OPPO,SIN)
celulares('Celulares',tres)
celulares('CelularesLlena',llena+lista(todos))
celulares('CelularesLlenaChico',llena+lista(todos,7,dibujo=suelto),10,tam=CHICO)
celulares('CelularesSoloEste',cuantos("1 de 5 celulares abiertos")+lista(()))
celulares('CelularesUno',f'<p style="margin: 0; padding: 0 6px; font-size: 15px; line-height: 1.45">Tu plan permite usar un celular a la vez. Si entras en otro, este se cierra.</p>'+lista(()))
celulares('CelularesSinInternet',necesita(parejo('Necesitas internet para cerrar un celular.'))+cuantos("3 de 5 celulares abiertos")+lista((REDMI,MOTO),boton=lambda n: apagado(cerrar(n))))
# Como en 26: «No» abajo y lleno
si=f'<button type="button" style="min-height: 56px; border-radius: 28px; border: 1.5px solid {RED}; background: #ffffff; color: {RED}; font: inherit; font-size: 17px; font-weight: 600">Sí, cerrar</button>'
pregunta=f'<div aria-hidden="true" style="position: absolute; inset: 0; background: rgba(14,42,34,0.35)"></div><section role="alertdialog" aria-label="¿Cerrar Redmi 23053RN02A?" style="position: absolute; left: 0; right: 0; bottom: 0; box-sizing: border-box; padding: 24px 20px 20px; border-radius: 30px 30px 0 0; background: linear-gradient(160deg, #e3f3ec, #fbf0e5); display: flex; flex-direction: column; gap: 12px"><h2 style="margin: 0; font-size: 22px; line-height: 1.3; font-weight: 700; text-align: center; text-wrap: balance">¿Cerrar Redmi 23053RN02A?</h2><div style="{CARD}; background: #ffffff; padding: 14px 18px; text-align: center; font-size: 16px; line-height: 1.45; text-wrap: balance">Dejará de ver tus ventas y tus datos. Para volver a entrar pedirá el PIN.</div><p style="margin: 0; padding: 0 4px 4px; font-size: 15px; line-height: 1.45; text-align: center; text-wrap: balance; color: {MUT}">Si le faltan ventas por enviar, se enviarán cuando vuelva a entrar.</p>{si}{btn("No","Celulares.dc.html",False)}</section>'
celulares('CelularesPregunta',tres,over=pregunta)
visto=f'<span style="width: 38px; height: 38px; flex: none; border-radius: 50%; background: {GB}; display: flex; align-items: center; justify-content: center">{ic("check",21,"#ffffff",2.8)}</span>'
quedo=f'<section role="status" style="{CARD}; background: #ffffff; padding: 16px; display: flex; flex-direction: column; gap: 14px"><div style="display: flex; align-items: center; gap: 12px">{visto}<div style="flex: 1; min-width: 0; font-size: 15px; line-height: 1.45; text-wrap: balance"><strong style="display: block; font-size: 16px; line-height: 1.35; font-weight: 600; text-wrap: balance">Redmi 23053RN02A quedó cerrado.</strong>¿Lo perdiste? Cambia también tu PIN.</div></div>{claro("Cambiar mi PIN","CambiarPin.dc.html","lock")}</section>'
celulares('CelularesCerrado',quedo+cuantos("2 de 5 celulares abiertos")+lista((MOTO,)))

# 33 Ya no entran más celulares: en lugar del formulario de «Ingreso»
def opcion(c,i,elegido,alto,chico):
    marca=f'<span style="width: 28px; height: 28px; flex: none; box-sizing: border-box; border-radius: 50%; {f"background: {GRN}" if elegido else f"border: 2px solid {MUT}; background: #ffffff"}; display: flex; align-items: center; justify-content: center">{ic("check",17,"#ffffff",3) if elegido else ""}</span>'
    fondo='background: #d6eee4; border-radius: 16px; margin: 4px -8px; padding-left: 8px; padding-right: 12px' if elegido else ''
    return f'<div role="radio" aria-checked="{"true" if elegido else "false"}" style="{RAYA+"; " if i and not elegido else ""}min-height: 62px; box-sizing: border-box; padding: {alto}px 4px {alto}px 0; display: flex; align-items: center; gap: 10px; {fondo}">{suelto if chico else dibujo}{textos(c[0],usado(c))}{marca}</div>'
def tope(clave,cinco,elegido=None,encima='',tam=(W,H)):
    chico=tam==CHICO
    filas_=''.join(opcion(c,i and i-1!=elegido,i==elegido,6 if chico else 9,chico) for i,c in enumerate(cinco))
    boton=btn("Elige un celular","#",False).replace('<a href="#"','<a aria-disabled="true"') if elegido is None else btn("Cerrar ese y entrar","InicioB.dc.html",False)
    # El botón es fijo: si la lista no cabe, pasa por debajo
    fijo=foot(encima+(apagado(boton) if elegido is None else boton))
    if chico: fijo=fijo.replace('bottom: 20px','bottom: 14px')
    titulo=f'<div style="padding: 0 6px"><h2 style="margin: 0; font-size: {20 if chico else 23}px; line-height: 1.3; font-weight: 700">Ya no entran más celulares</h2><p style="margin: {2 if chico else 6}px 0 0; font-size: {14 if chico else 16}px; line-height: 1.45">Tu plan permite 5 celulares a la vez. Elige cuál cerrar para entrar en este.</p></div>'
    screen(clave,'Ya no entran más celulares',top("Ingresar","Ingreso.dc.html")+titulo+f'<div role="radiogroup" aria-label="Elige cuál cerrar para entrar en este." style="{CARD}; padding: 2px 12px">{filas_}</div>',gap=6 if chico else 14,over=fijo,tam=tam)
cinco=(SAMSUNG,)+todos
tope('Tope',cinco)
tope('TopeChico',cinco,tam=CHICO)
tope('TopeElegido',cinco,1)
NUEVO=("Infinix","hoy, 10:44 a. m.","hoy")
tope('TopeOtraLista',(NUEVO,)+cinco[:4],encima=aviso(parejo('Entró otro celular mientras elegías. Elige otra vez.')))
screen('TopeVacia','Ya no entran más celulares',top("Ingresar","Ingreso.dc.html")+vacio("celular","Ya no entran más celulares",f'<p style="margin: 0; font-size: 16px; line-height: 1.5; color: {MUT}">Tu bodega ya usa todos los celulares que permite su plan. Pídele al dueño que cierre uno: en su celular, en «Ajustes».</p>').replace('<p role="status" style="margin: 0; font-size: 20px; line-height: 1.4; font-weight: 600">Ya no entran más celulares</p>','<h2 style="margin: 0; font-size: 23px; line-height: 1.3; font-weight: 700">Ya no entran más celulares</h2>'),gap=16)

# 20b Ingreso: por qué se cerró. Los campos llegan vacíos
screen('IngresoCerrado','Ingresar',f'''{top("Ingresar","MainB.dc.html")}
<div style="position: relative; display: flex; flex-direction: column; align-items: center; gap: 8px; padding: 12px 0 4px">{im("tienda",112,"filter: drop-shadow(0 12px 12px rgba(60,50,30,0.18))")}<h2 style="margin: 0; font-size: 25px; font-weight: 700">Hola de nuevo</h2></div>
{field("Tu celular","",pre="+51")}
{pin(-1,"Tu PIN","")}
{aviso("Entraron con tu cuenta desde otro celular. Tu plan permite usar uno a la vez.")}
<details style="{CARD}; padding: 4px 16px" open><summary style="min-height: 44px; display: flex; align-items: center; gap: 8px; font-size: 16px; font-weight: 600; color: {GRN}; cursor: pointer">¿Olvidaste tu PIN?</summary><p style="margin: 0; padding: 0 0 14px; font-size: 14px; line-height: 1.5; color: {MUT}">Escríbenos por WhatsApp desde tu número registrado y te enviaremos un PIN nuevo.</p></details>''',gap=15,over=foot(btn("Ingresar","Productos.dc.html")+link("Crear mi bodega","Registro.dc.html","margin: -4px 0 -10px")))
