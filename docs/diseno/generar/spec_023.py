"""Spec 023: vendedores, y completar o anular una compra. Por revisar por el usuario. Textos: `valores.md`. Vendedores, el 28 de diciembre; las compras, el 22, como en la 016. Nombres y celulares inventados. En lo del vendedor no hay costo, ganancia ni gasto."""
from kit import *
from aprobadas import field, hint, sheet
from spec_002 import basket, link, pin
from spec_003 import aviso, fila, icono
from spec_005 import acciones, alto, cuadro
from spec_006 import claro
from spec_007 import bodega, pantalla, salir
from spec_009 import dia, rojo_texto, suma, vacio
from spec_010 import CIRCULOS, inicial
from spec_013 import MOTO, OPPO, REDMI, SAMSUNG, cabeza as cabeza_celulares, cerrar, cuantos, dibujo, parejo, renglon as fila_celular, textos, usado, visto
from spec_014 import AMB, entera, fijo
from spec_015 import caja, cuadros as cuadros_resumen, barras, de_hoy, resumen, vendiste
from spec_016 import cabeza as cabeza_gastos, compra, lados
from spec_017 import LLEGO, alta, barra, fecha, pila
from spec_018 import cabeza, grande
from spec_019 import LLENO, detalle, elegida, formulario, imprimible
from spec_022 import nombres
from spec_028 import guardados

# 48 Vendedores. El número y el estado van debajo del nombre: así uno largo no se parte
def vendedor(nombre,cel,estado,acceso=True):
    c=INK if acceso else MUT
    return f'<a href="{"Maria" if acceso else "MariaSinAcceso"}.dc.html" style="{CARD}; min-height: 66px; padding: 11px 12px; display: flex; align-items: center; gap: 12px; color: {c}; text-decoration: none">{inicial(nombre[0])}<span style="flex: 1; min-width: 0"><strong style="display: block; font-size: 16px; line-height: 1.35; font-weight: 600; overflow-wrap: anywhere">{nombre}</strong><span style="display: block; font-size: 14px; line-height: 1.4; color: {MUT}">{cel}</span><span style="display: block; font-size: 14px; line-height: 1.4; color: {c}">{entera(estado)}</span></span>{ic("next",20,MUT)}</a>'
CIRCULOS.setdefault('R',CIRCULOS['C'])
M,X,R="900&nbsp;000&nbsp;002","900&nbsp;000&nbsp;003","900&nbsp;000&nbsp;004"
YA_NO,SIN_PLAN="Ya no puede entrar.","Tu plan Básico no incluye vendedores."
maria=vendedor("María",M,"Usó la app hoy, 10:40 a. m.")
maximiliano=vendedor("Maximiliano",X,"Falta que cree su PIN. Su código vence mañana, 10:40 a. m.")
rosa=vendedor("Rosa",R,YA_NO,False)
CINCO=parejo("Hasta 5 celulares a la vez, contando el tuyo.")
cab=cabeza("Vendedores","AjustesH.dc.html")
agregar=btn("Agregar vendedor","VendedorNuevo.dc.html",False,icon="plus")
arriba=lambda t: cuantos(t,CINCO).replace("<br>","")
tres=arriba("2 vendedores")+maria+maximiliano+h2("Sin acceso")+rosa
screen('Vendedores','Vendedores',cab+tres,gap=12,over=fijo(agregar))
screen('VendedoresChico','Vendedores',cab+tres,gap=10,over=fijo(agregar,alto=14),tam=CHICO)
gente=f'<div style="padding: 48px 0 0; display: flex; flex-direction: column; align-items: center; gap: 18px; text-align: center">{im("tienda",150,"filter: drop-shadow(0 16px 16px rgba(60,50,30,0.2))")}<div role="status"><p style="margin: 0; font-size: 20px; line-height: 1.4; font-weight: 600">Todavía no tienes vendedores.</p><p style="margin: 8px 0 0; font-size: 16px; line-height: 1.5; color: {MUT}; text-wrap: balance">Venderán con su celular y no verán tus costos, ganancias ni gastos.</p></div></div>'
screen('VendedoresNinguno','Vendedores',cab+gente,gap=12,over=fijo(agregar))
basico=f'<section style="{CARD}; padding: 16px"><p style="margin: 0; font-size: 16px; line-height: 1.5">{SIN_PLAN} Con el plan Negocio puedes tener hasta 10.</p></section>'
screen('VendedoresBasico','Vendedores',cab+basico+h2("Sin acceso")+vendedor("María",M,YA_NO,False)+vendedor("Maximiliano",X,YA_NO,False),gap=12)
screen('VendedoresSinInternet','Vendedores',cab+vacio("celular","Necesitas internet para ver tus vendedores.",btn("Probar de nuevo","Vendedores.dc.html",st="align-self: stretch")),gap=16)
quedo=f'<section role="status" style="{CARD}; background: #ffffff; padding: 16px; display: flex; flex-direction: column; gap: 14px"><div style="display: flex; align-items: center; gap: 12px">{visto}<div style="flex: 1; min-width: 0; font-size: 15px; line-height: 1.45"><strong style="display: block; font-size: 16px; line-height: 1.35; font-weight: 600; overflow-wrap: anywhere">María ya no puede entrar.</strong>¿Sabe tu PIN? Cámbialo.</div></div>{claro("Cambiar mi PIN","CambiarPinC.dc.html","lock")}</section>'
screen('VendedoresQuitada','Vendedores',cab+quedo+arriba("1 vendedor")+maximiliano+h2("Sin acceso")+rosa+vendedor("María",M,YA_NO,False),gap=12,over=fijo(agregar))

# 49 Agregar vendedor
def nuevo(clave,nombre='',cel='',n=-1,error='',tam=(W,H)):
    campos=field("Su nombre",nombre)+field("Su celular",cel,pre="+51")+pin(n,"Tu PIN",hint(parejo("Te lo pedimos para que nadie dé acceso sin ti.")))
    screen(clave,'Agregar vendedor',cabeza("Agregar vendedor","Vendedores.dc.html")+campos,gap=16,over=foot(error+btn("Crear su código","VendedorCodigo.dc.html")),tam=tam)
nuevo('VendedorNuevo')
nuevo('VendedorNuevoChico',tam=CHICO)
nuevo('VendedorConCuenta',"María","900 000 002",6,aviso("Ese número ya tiene cuenta en Mi Bodega. Usa otro, o que su otra bodega le quite primero el acceso.").replace('font-weight: 500','line-height: 1.45; font-weight: 500'))

# 50 Código para María. Sin «‹»: se sale solo con «Listo», porque el código no se vuelve a mostrar. En el chico, el caso más alto
def codigo_para(clave,antes='',tam=(W,H)):
    chico=tam==CHICO
    codigo_=f'<section style="padding: {16 if chico else 24}px 8px; border-radius: 22px; background: linear-gradient(115deg, #cdeadf 0%, #e6f2ea 55%, #fbe3d2 100%); border: 1px solid #ffffff; text-align: center"><strong style="display: block; font-size: 32px; line-height: 1.35; font-weight: 700; white-space: nowrap">1234 5678 9012</strong><span style="font-size: {14 if chico else 15}px; line-height: 1.45">Vence el 29/12/2026, 10:40. Sirve una vez.</span></section>'
    dice=f'<div style="padding: 0 4px; display: flex; flex-direction: column; gap: 6px; font-size: 16px; line-height: 1.5"><p style="margin: 0">Con él crea su propio PIN en su celular.</p>{f"""<p style="margin: 0">{parejo(antes)}</p>""" if antes else ""}</div>'
    screen(clave,'Código para María','<header style="min-height: 48px; display: flex; align-items: center; justify-content: center"><h1 style="margin: 0; font-size: 20px; font-weight: 600; text-align: center">Código para María</h1></header>'+codigo_+dice+pila(btn("Enviar por WhatsApp","#",False,icon="chat"),ghost("Listo","Vendedores.dc.html"),gap=10)+f'<div style="padding: 0 4px">{hint("Al salir de aquí no se vuelve a mostrar. Si lo pierde, crea otro.")}</div>',gap=14 if chico else 18,tam=tam)
codigo_para('VendedorCodigo')
codigo_para('VendedorCodigoChico',"Mientras no lo use, vale su PIN de antes.",CHICO)

# 51 María. El PIN va junto al botón que lo pide, en la misma tarjeta; «Quitarle el acceso» no lo pide y va aparte
def persona(estado,boton,abajo=''):
    ficha=f'<section style="{CARD}; padding: 14px 16px; display: flex; align-items: center; gap: 14px">{inicial("M")}<span><strong style="display: block; font-size: 17px; line-height: 1.4; font-weight: 600">{M}</strong><span style="font-size: 15px; line-height: 1.45; color: {MUT}">{entera(estado)}</span></span></section>'
    pide=f'<section style="{CARD}; padding: 16px; display: flex; flex-direction: column; gap: 16px">{pin(-1,"Escribe tu PIN","").replace("background: rgba(255,255,255,0.92); border: 1px solid #ffffff","background: #ffffff; border: 1px solid #b5c8bf")}{btn(boton,"VendedorCodigo.dc.html",False,"font-size: 16px")}</section>'
    return cabeza("María","Vendedores.dc.html")+ficha+pide+abajo
quitar=ghost("Quitarle el acceso","MariaPregunta.dc.html",c=RED,st=f"background: #ffffff; border: 1.5px solid {RED}")
con=persona("Usó la app hoy, 10:40 a. m.","Crear un código para su PIN",quitar)
screen('Maria','María',con,gap=16)
screen('MariaSinAcceso','María',persona(YA_NO,"Volver a darle acceso"),gap=16)
# La hoja de 26, 32 y 37: «No» abajo y lleno
def pregunta(titulo,cuerpo,si,no): return f'<div aria-hidden="true" style="position: absolute; inset: 0; background: rgba(14,42,34,0.35)"></div><section role="alertdialog" aria-label="{titulo}" style="position: absolute; left: 0; right: 0; bottom: 0; box-sizing: border-box; padding: 24px 20px 20px; border-radius: 30px 30px 0 0; background: linear-gradient(160deg, #e3f3ec, #fbf0e5); display: flex; flex-direction: column; gap: 12px"><h2 style="margin: 0; font-size: 22px; line-height: 1.3; font-weight: 700; text-align: center; text-wrap: balance">{titulo}</h2>{cuerpo}<button type="button" style="min-height: 56px; border-radius: 28px; border: 1.5px solid {RED}; background: #ffffff; color: {RED}; font: inherit; font-size: 17px; font-weight: 600">{si}</button>{btn("No",no,False)}</section>'
parrafo=lambda t: f'<p style="margin: 0; padding: 0 4px 4px; font-size: 15px; line-height: 1.5">{t}</p>'
screen('MariaPregunta','María',con,gap=16,over=pregunta("¿Quitarle el acceso a María?",parrafo("Su celular se cierra apenas tenga internet. Lo que ya vendió se queda en tus cuentas, y lo que le falte enviar entrará para que lo revises."),"Sí, quitar","Maria.dc.html"))

# 18h Ajustes: «Vendedores» va tras «Mi plan»
clave_=fila(icono("lock"),"Cambiar mi PIN","Te pedirá el PIN de ahora",True,"CambiarPinC.dc.html")
de_todos=nombres+fila(icono("tag"),"Tamaño de etiquetas","Hoja A4",True,"EtiquetasB.dc.html")+fila(icono("print"),"Tiquetera","Impresora 58 · papel angosto",True,"Tiquetera.dc.html")+clave_
sale=salir("Para volver necesitas tu celular y tu PIN")
def ajustes(clave,filas_): screen(clave,'Ajustes',cabeza("Ajustes","InicioK.dc.html")+guardados+f'<div style="{CARD}; padding: 6px 12px">{filas_}</div>{pantalla}',gap=14)
ajustes('AjustesH',bodega+fila(icono("fecha"),"Mi plan","Negocio, hasta el 6 de febrero",True,"MiPlan.dc.html")+fila(icono("gente"),"Vendedores","2 con acceso",True,"Vendedores.dc.html")+de_todos+fila(icono("phone"),"Celulares con tu cuenta","Mira cuáles están abiertos",True,"CelularesNombres.dc.html")+sale)
ajustes('AjustesVendedor',bodega+de_todos+sale)

# 32c Celulares: el nombre, en su renglón. Los del dueño van sin nombre
def de(c,quien=''): return fila_celular(dibujo+textos(c[0],((f'<strong style="font-weight: 600; color: {INK}">{quien}</strong>',) if quien else ())+usado(c))+cerrar(c[0]),1,10)
este=fila_celular(dibujo+textos(SAMSUNG[0],(f'<strong style="font-weight: 600">Este celular</strong>',),GRN),0,10)
screen('CelularesNombres','Celulares con tu cuenta',grande(cabeza_celulares)+cuantos("4 de 5 celulares abiertos")+f'<div style="{CARD}; padding: 2px 12px">{este}{de(REDMI,"María")}{de(MOTO)}{de(OPPO,"Maximiliano")}</div>',gap=14)

# 01d Bienvenida
screen('BienvenidaCodigo','Bienvenida',f'''<div style="width: 56px; height: 56px; border-radius: 50%; background: rgba(255,255,255,0.75); display: flex; align-items: center; justify-content: center">{ic("scan",27,GRN,2)}</div>
<h1 style="margin: 14px 0 0; font-size: 39px; line-height: 1.14; font-weight: 700; letter-spacing: -0.5px"><span style="color: {GRN}">Tu bodega,</span><br>en tu celular</h1>
<p style="margin: 0; max-width: 300px; font-size: 17px; line-height: 1.5; color: {MUT}">Escanea, vende y lleva la cuenta de tu stock y tus fiados.</p>
<div style="display: flex; align-items: center; gap: 14px; margin-top: 4px">{btn("Empezar","Registro.dc.html",st="min-width: 178px")}{link("Ya tengo cuenta","Ingreso.dc.html","white-space: nowrap")}</div>
{link("Tengo un código","CrearPin.dc.html","align-self: flex-start; padding: 0 24px")}''',over=basket+foot(f'<div style="{CARD}; border-radius: 26px; min-height: 56px; padding: 10px 18px; display: flex; align-items: center; justify-content: center; gap: 10px; font-size: 15px; font-weight: 500">{ic("check",21,GRN,2.4)}<span>Vende aunque se vaya el internet</span></div>'),gap=12)

# Lo del vendedor. 10i Detalle: el cuadro del stock, a todo lo ancho
stock=lambda n: cuadro(n,"en stock")
screen('ProductoVendedor','Detalle del producto',detalle+stock("24")+acciones()+imprimible,gap=12,over=barra("Productos"))
mantequilla=grande(alto("caja","Mantequilla con sal 200 g","Se vende por unidad","S/&nbsp;5.20")).replace("left: 105px; top: 50px","left: 90px; top: 50px").replace("font-size: 30px;","font-size: 30px; white-space: nowrap;")
screen('ProductoVendedorChico','Detalle del producto',mantequilla+stock("12")+acciones()+imprimible,gap=12,over=barra("Productos"),tam=CHICO)
formulario('ProductoNuevoVendedor',elegida,**LLENO,precio="4.50",cuantos="24",dueno=False)
llega=field("¿Cuánto llegó?","10",post="unidades",big=True)+fecha(LLEGO,"10","1","27",hint("Vence el 10 de enero de 2027, en 19 días.",INK),hint("Lo que ya tienes vence el 24 de diciembre de 2026. Te avisará por lo que venza primero."))+field("Precio de venta","4.50","S/",big=True)
alta('LlegoVendedor',24,llega,262,gap=14)
# Bajado hasta el final: de «Lo que más vendiste» se pasa a la caja, sin «Gastos»
resumen('ResumenVendedor',vendiste("S/ 57.50")+cuadros_resumen(False,"5","S/ 24.70")+barras()+de_hoy+caja,sube=176)

# 35b Compras: a la que le falta el monto lo dice, en su renglón
FALTA=f'<span style="display: block; margin-top: 2px; font-weight: 500; text-wrap: balance; color: {AMB}">Falta lo que pagaste. Toca para escribirlo.</span>'
def sin_monto(n,cuanto,cuando,quien): return compra(n,cuanto,cuando,quien,"—").replace("GastoPregunta.dc","Compra.dc").replace(f'{cuando} · {quien}</span>',f'{cuando} · {quien}{FALTA}</span>')
una=lambda *a: compra(*a).replace("GastoPregunta.dc","CompraPregunta.dc")
lista=una("Pan francés","50","Hoy","Panadería San Juan","S/ 10.00")+una("Leche Gloria 400 g","10","Hoy","Distribuidora de ejemplo","S/ 42.00")+sin_monto("Gaseosa 500 ml","6","20 de diciembre","La anotó María")+una("Papa amarilla","20 kg","19 de diciembre","","S/ 45.00")+sin_monto("Jabón","12","18 de diciembre","Distribuidora de ejemplo")
assert lista.count("Falta lo que")==2
compras=grande(cabeza_gastos)+lados(1)+dia("Este mes",False)+suma("S/ 97.00","5 compras","2 sin lo que pagaste").replace("Vendiste","Compraste")+lista+f'<div style="padding: 0 6px">{hint("Una compra se anota en su producto, con «Llegó más».")}</div>'
screen('GastosComprasB','Gastos y compras',compras,gap=10)

# 52 Compra: la hoja, sobre la lista
def completar(clave,tam=(W,H)):
    chico=tam==CHICO
    titulo=f'<div style="display: flex; align-items: center; gap: 12px">{pic("gaseosa",50,38)}<div style="flex: 1; min-width: 0"><h2 style="margin: 0; font-size: 20px; line-height: 1.3; font-weight: 600">Compra</h2><span style="display: block; font-size: 15px; line-height: 1.4; color: {MUT}">Gaseosa 500 ml · 6<br>20 de diciembre<br>La anotó María</span></div>{rnd("close","Cerrar","GastosComprasB.dc.html",48)}</div>'
    hoja=sheet(titulo+field("¿Cuánto pagaste por todo?","15.00","S/",big=True)+field("¿A quién le compraste? (opcional)","Distribuidora de ejemplo")+hint("Vale para lo que vendas desde ahora. Lo ya vendido no cambia.",INK)+btn("Guardar","GastosComprasB.dc.html")+rojo_texto("Anular compra","CompraPregunta.dc.html","margin: -6px 0 -14px"))
    screen(clave,'Compra',compras,gap=10,over=hoja,tam=tam)
completar('Compra')
completar('CompraChico',CHICO)
que=f'<div style="{CARD}; background: #ffffff; padding: 14px 18px; text-align: center; font-size: 17px; line-height: 1.45">Pan francés · 50<strong style="display: block; font-size: 34px; line-height: 1.25; font-weight: 700">S/ 10.00</strong><span style="font-size: 15px; color: {MUT}">Hoy</span></div>'
screen('CompraPregunta','Compra',compras,gap=10,over=pregunta("¿Anular esta compra?",que+parrafo("Se restan del stock, salvo que alguien lo haya contado después. El costo vuelve al de antes. No cambian el precio ni lo ya vendido, y no se puede deshacer."),"Sí, anular","GastosComprasB.dc.html"))
