"""Spec 016: gastos y compras del mes, anotar un gasto y quitarlo. Por revisar por el usuario. Las cifras son las de `valores.md`, vistas el martes 22 de diciembre."""
from kit import *
from aprobadas import field, hint, seg, sheet
from spec_003 import aviso
from spec_007 import apagado
from spec_009 import dia, suma, vacio
from spec_010 import numeros
from spec_014 import fijo
from spec_015 import FIADO, PAGOS, barra, barras, caja, cuadrar, cuadros, de_hoy, enlace, entero, mas_vendiste, martes, resumen, sin_costo, vendiste

# 16c Resumen: la tarjeta «Gastos», entre «Lo que más vendiste» y «Para cuadrar tu caja»
def tarjeta_gastos(monto=None):
    if monto is None: arriba,debajo,ir='',f'<p style="margin: 0; font-size: 15px; line-height: 1.45">No anotaste gastos.</p>',"Anotar un gasto"
    else: arriba,debajo,ir=f'<strong style="font-size: 18px; font-weight: 700; white-space: nowrap">{monto}</strong>',hint("No están restados de tu ganancia ni de tu efectivo."),"Ver gastos"
    return f'<div style="{CARD}; padding: 14px 16px 2px"><div style="margin: 0 0 4px; display: flex; align-items: baseline; justify-content: space-between; gap: 10px"><h2 style="margin: 0; font-size: 15px; font-weight: 600">Gastos</h2>{arriba}</div>{debajo}{enlace(ir,"Gastos.dc.html")}</div>'
semana=vendiste("S/ 466.70")+cuadros("S/ 126.60","18","S/ 267.60")+sin_costo+barras()+mas_vendiste(("queso","Queso fresco","13.301 kg","S/ 292.63"),("leche","Leche Gloria 400 g","29","S/ 130.50"),("papa","Papa amarilla","3.126 kg","S/ 10.94"))
resumen('ResumenGastos',semana+tarjeta_gastos("S/ 26.50")+cuadrar(FIADO.format("S/ 23.57"),PAGOS),1,sube=346)
resumen('ResumenSinGastos',vendiste("S/ 57.50")+martes+sin_costo+barras()+de_hoy+tarjeta_gastos()+caja,sube=382)

# 35 Gastos y compras. El tacho y no «›»: tocar un gasto pregunta si se quita
cabeza=top("Gastos y compras","ResumenGastos.dc.html")
lados=lambda i: seg(["Gastos","Compras"],i).replace('min-height: 44px','min-height: 48px')
def renglon(titulo,debajo,monto,icono,lector): return f'<a href="GastoPregunta.dc.html" aria-label="{lector}" style="{CARD}; padding: 10px 12px 10px 16px; min-height: 66px; display: flex; align-items: center; gap: 10px; color: {INK}; text-decoration: none"><span style="flex: 1; min-width: 0"><strong style="display: block; font-size: 15px; line-height: 1.4; font-weight: 600">{titulo}</strong><span style="display: block; font-size: 14px; line-height: 1.45; color: {MUT}">{debajo}</span></span><strong style="font-size: 16px; font-weight: 600; white-space: nowrap">{monto}</strong>{ic(icono,20 if icono=="trash" else 18,MUT)}</a>'
LISTA=[("Bolsas","Hoy",1200),("Pasajes al mercado","20 de diciembre",1450),("Luz","15 de diciembre",8640),("Alquiler","1 de diciembre",35000)]
s=lambda c: f'S/ {c/100:.2f}'
total=lambda l: s(sum(m for _,_,m in l))
assert total(LISTA)=="S/ 462.90" and sum((1000,4200,4500))==9700
def gastos(l=LISTA): return dia("Este mes")+suma(total(l),f"{len(l)} gastos").replace("Vendiste","Gastaste")+''.join(renglon(n,d,s(m),"trash",f"Quitar {n}, {s(m)}, {d}") for n,d,m in l)
anotar=btn("Anotar gasto","GastoNuevo.dc.html",False,icon="plus")
screen('Gastos','Gastos y compras',cabeza+lados(0)+gastos(),gap=11,over=fijo(anotar))
def compra(n,cuanto,cuando,quien,monto): return renglon(f'{n} <span style="font-weight: 400; color: {MUT}; white-space: nowrap">· {cuanto}</span>',cuando+(f' · {quien}' if quien else ''),monto,"next",f"{n}, {cuanto}, {cuando}, {monto}")
compras=compra("Pan francés","50","Hoy","Panadería San Juan","S/ 10.00")+compra("Leche Gloria 400 g","10","Hoy","Distribuidora de ejemplo","S/ 42.00")+compra("Papa amarilla","20 kg","19 de diciembre","","S/ 45.00")+compra("Jabón","12","18 de diciembre","Distribuidora de ejemplo","—")
screen('GastosCompras','Gastos y compras',cabeza+lados(1)+dia("Este mes",False)+suma("S/ 97.00","4 compras","1 sin lo que pagaste").replace("Vendiste","Compraste")+compras+f'<div style="padding: 0 6px">{hint("Una compra se anota en su producto, con «Llegó más».")}</div>',gap=11)
screen('GastosVacia','Gastos y compras',cabeza+lados(0)+dia("Este mes")+vacio("monedas","Este mes no anotaste gastos."),gap=11,over=fijo(anotar))
necesita=f'<div style="margin-top: -6px; text-align: center">{hint("Necesita internet")}</div>'
screen('GastosSinInternet','Gastos y compras',cabeza+lados(0)+vacio("celular","Para ver tus gastos necesitas internet.",btn("Probar de nuevo","Gastos.dc.html",st="align-self: stretch")),gap=11,over=fijo(apagado(anotar)+necesita))
screen('GastosChico','Gastos y compras',cabeza+lados(0)+gastos().replace('padding: 16px 18px','padding: 9px 18px'),gap=11,over=fijo(anotar,alto=14),tam=CHICO)

# 36 Anotar gasto: la hoja, sobre la lista de antes de anotar la luz
SEIS=("Luz","Agua","Internet","Alquiler","Pasajes","Bolsas")
def tocar(elegido,fila=False): return f'<div style="display: flex; gap: 8px; {"margin: 0 -20px; padding: 0 20px; overflow: hidden" if fila else "flex-wrap: wrap"}">'+''.join(f'<button type="button" aria-pressed="{"true" if t==elegido else "false"}" style="min-height: 48px; padding: 0 16px; flex: none; border-radius: 24px; border: 1px solid #ffffff; background: {GB if t==elegido else "rgba(255,255,255,0.85)"}; color: {"#ffffff" if t==elegido else INK}; font: inherit; font-size: 15px; font-weight: 600; white-space: nowrap">{t}</button>' for t in SEIS)+'</div>'
def cuando(texto,despues): return f'<div style="display: flex; flex-direction: column; gap: 6px"><span style="font-size: 14px; font-weight: 500">¿Cuándo fue?</span>{dia(texto,True,despues).replace("align-self: center; min-width: 240px","background: rgba(255,255,255,0.9)").replace("Día anterior con ventas","Un día antes").replace("Día siguiente","Un día después")}</div>'
titulo=f'<div style="display: flex; align-items: center; justify-content: space-between"><h2 style="margin: 0; font-size: 21px; font-weight: 600">Anotar gasto</h2>{rnd("close","Cerrar","Gastos.dc.html",48)}</div>'
guardar=btn("Anotar gasto de S/ 86.40","Gastos.dc.html")
que=field("¿En qué gastaste?","Luz"); cuanto=field("¿Cuánto?","86.40","S/",big=True)
antes=[g for g in LISTA if g[0]!="Luz"]
assert total(antes)=="S/ 376.50"
detras=cabeza+lados(0)+gastos(antes)
def hoja(clave,dia_,despues,error=''): screen(clave,'Anotar gasto',detras,gap=11,over=fijo(anotar)+sheet(f'{titulo}<div style="display: flex; flex-direction: column; gap: 10px">{que}{tocar("Luz")}</div>{cuanto}{cuando(dia_,despues)}{error}{guardar}'))
hoja('GastoNuevo',"Hoy",False)
hoja('GastoSinRespuesta',"15 de diciembre",True,aviso("No hay conexión con el servidor. Toca el botón otra vez: no se anota dos veces.").replace('font-size: 15px','font-size: 15px; line-height: 1.45'))
# Con el teclado, los seis van en una fila que se desliza y el día queda abajo, al desplazar
chica=f'<div aria-hidden="true" style="position: absolute; inset: 0; background: rgba(14,42,34,0.45)"></div><section role="dialog" aria-label="Anotar gasto" style="position: absolute; left: 0; right: 0; top: 14px; bottom: 236px; box-sizing: border-box; padding: 12px 20px 10px; border-radius: 30px 30px 0 0; background: linear-gradient(160deg, #e3f3ec, #fbf0e5); display: flex; flex-direction: column; gap: 9px">{titulo}{que}{tocar("Luz",True)}{cuanto}<div style="margin-top: auto">{guardar}</div></section>{numeros}'
screen('GastoChico','Anotar gasto',detras,gap=8,over=chica,tam=CHICO)

# 37 ¿Quitar este gasto? «No» cae donde estaba «Anotar gasto»: ahí nunca hay una fila
def pregunta():
    si=f'<button type="button" style="min-height: 56px; border-radius: 28px; border: 1.5px solid {RED}; background: #ffffff; color: {RED}; font: inherit; font-size: 17px; font-weight: 600">Sí, quitar</button>'
    return f'<div aria-hidden="true" style="position: absolute; inset: 0; background: rgba(14,42,34,0.35)"></div><section role="alertdialog" aria-label="¿Quitar este gasto?" style="position: absolute; left: 0; right: 0; bottom: 0; box-sizing: border-box; padding: 24px 20px 20px; border-radius: 30px 30px 0 0; background: linear-gradient(160deg, #e3f3ec, #fbf0e5); display: flex; flex-direction: column; gap: 12px"><h2 style="margin: 0; font-size: 22px; line-height: 1.3; font-weight: 700; text-align: center">¿Quitar este gasto?</h2><div style="{CARD}; background: #ffffff; padding: 14px 18px; text-align: center; font-size: 17px; line-height: 1.45">Luz<strong style="display: block; font-size: 34px; line-height: 1.25; font-weight: 700">S/ 86.40</strong><span style="font-size: 15px; color: {MUT}">15 de diciembre</span></div><p style="margin: 0; padding: 0 4px 4px; font-size: 15px; line-height: 1.45">Deja de sumar en tus gastos. Si te equivocas, anótalo otra vez.</p>{si}{btn("No","Gastos.dc.html",False)}</section>'
screen('GastoPregunta','Gastos y compras',cabeza+lados(0)+gastos(),gap=11,over=fijo(anotar)+pregunta())
