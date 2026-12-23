"""Spec 010: fiar, clientes y su cuenta. Por revisar por el usuario. Los nombres son inventados."""
from kit import *
from aprobadas import cust, field, hint, hero, method, price, sheet, tagb
from spec_003 import SUAVE, aviso
from spec_006 import cobrar, filas, listo, nota, saludo, suelto, sueltos, ver
from spec_007 import apagado, faltan, lineas, no_borres, que_abre, venta as por_enviar, volver
from spec_009 import arriba, co01, cuando
from spec_028 import boton_imprimir, sello

CIRCULOS={"C":("#cfe9de","#0a5a41"),"J":("#fbdcc6","#7d3a12"),"M":("#dfe3f3","#34406f"),"L":("#f8ecc4","#694a05")}
def inicial(l,s=46):
    b,c=CIRCULOS[l]; return f'<span aria-hidden="true" style="width: {s}px; height: {s}px; flex: none; border-radius: 50%; background: {b}; color: {c}; font-size: {round(s*.42)}px; font-weight: 600; display: flex; align-items: center; justify-content: center">{l}</span>'
def redondel(on): return f'<span aria-hidden="true" style="width: 26px; height: 26px; flex: none; box-sizing: border-box; border-radius: 50%; {"background: "+GRN if on else "border: 2px solid #8fa59b"}; display: flex; align-items: center; justify-content: center">{ic("check",15,"#ffffff",3.4) if on else ""}</span>'

# La barra: queda libre el lugar de «Resumen», para que escanear no se corra
def barra(activa):
    def punto(texto,icono,destino):
        on=texto==activa; c=GRN if on else MUT
        return f'<a href="{destino}.dc.html"{" aria-current=\"page\"" if on else ""} style="min-height: 56px; color: {c}; font-size: 14px; font-weight: {600 if on else 500}; text-decoration: none; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px">{ic(icono,24,c,2.2 if on else 1.8)}<span>{texto}</span></a>'
    centro=f'<a href="EscanearF.dc.html" aria-label="Escanear" style="justify-self: center; margin-top: -30px; width: 68px; height: 68px; border-radius: 50%; background: {GB}; border: 5px solid #ffffff; box-sizing: border-box; box-shadow: 0 10px 22px rgba(10,100,73,0.35); display: flex; align-items: center; justify-content: center">{ic("scan",29,"#ffffff",2)}</a>'
    return f'<nav aria-label="Secciones" style="position: absolute; left: 0; right: 0; bottom: 0; height: 82px; box-sizing: border-box; padding: 8px 6px 12px; border-radius: 28px 28px 0 0; background: rgba(255,255,255,0.93); box-shadow: 0 -8px 24px rgba(31,84,68,0.09); display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); align-items: center">{punto("Inicio","home","InicioG")}{punto("Productos","box","ProductosD")}{centro}{punto("Fiados","book","FiadosB")}<span></span></nav>'

# 07b Cobrar, con «Fiado»
MEDIOS=[("billete","Efectivo","Calcula el vuelto"),("celular","Yape / Plin","Pago con el celular"),("tarjeta","Tarjeta","Débito o crédito"),("libreta","Fiado","Se anota en su cuenta")]
medios=f'<div role="radiogroup" aria-label="¿Cómo paga?" style="{CARD}; padding: 6px; display: flex; flex-direction: column; gap: 2px">{"".join(method(i,n,d,n=="Fiado") for i,n,d in MEDIOS)}</div>'.replace('font-size: 13px','font-size: 14px')
def en_fila(i,n):
    on=n=="Fiado"
    return f'<button type="button" aria-pressed="{"true" if on else "false"}" style="position: relative; min-height: 64px; padding: 6px 2px; border: 0; border-radius: 16px; background: {"#ffffff" if on else "transparent"}; color: {INK}; font: inherit; font-size: 14px; font-weight: {600 if on else 500}; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px">{im(i,32)}<span style="white-space: nowrap">{n}</span><span aria-hidden="true" style="position: absolute; top: 3px; right: 3px; transform: scale(0.8)">{redondel(on)}</span></button>'
medios_bajo=f'<div role="radiogroup" aria-label="¿Cómo paga?" style="{CARD}; padding: 5px; display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 2px">{"".join(en_fila(i,n) for i,n,_ in MEDIOS)}</div>'
def persona(l,nombre,debe,on=False,deberia=''):
    segundo=f'<span style="display: block; font-size: 14px; line-height: 1.35; font-weight: 600; color: {GRN}">{deberia}</span>' if deberia else ''
    return f'<button type="button" aria-pressed="{"true" if on else "false"}" style="min-height: 58px; padding: 6px 14px 6px 8px; border: 0; border-radius: 16px; background: {"#ffffff" if on else "transparent"}; color: {INK}; font: inherit; text-align: left; display: flex; align-items: center; gap: 12px">{inicial(l)}<span style="flex: 1; min-width: 0; font-size: 16px; line-height: 1.35; font-weight: 600">{nombre}<span style="display: block; font-size: 14px; line-height: 1.35; font-weight: 400; color: {MUT}">{debe}</span>{segundo}</span>{redondel(on)}</button>'
carmen=lambda on: persona("C","Sra. Carmen","Ya debe S/&nbsp;12.50",on,"Con esta deberá S/&nbsp;29.50" if on else '')
julio=persona("J","Don Julio","Ya debe S/&nbsp;8.50"); lucia=persona("L","Lucía","Sin deuda")
buscar_otro=f'<a href="BuscarCliente.dc.html" style="min-height: 48px; padding: 0 14px 0 8px; color: {GRN}; font-size: 16px; font-weight: 600; text-decoration: none; display: flex; align-items: center; gap: 12px"><span style="width: 46px; display: flex; justify-content: center">{ic("search",22,GRN)}</span>Buscar otro cliente</a>'
gente=lambda *p: f'<div style="{CARD}; padding: 6px; display: flex; flex-direction: column; gap: 2px">{"".join(p)}{buscar_otro}</div>'
def a_quien(puede=True):
    mas=f'<a href="ClienteNuevo.dc.html" style="min-height: 48px; color: {GRN}; font-size: 15px; font-weight: 600; text-decoration: none; display: flex; align-items: center">+ Cliente nuevo</a>'
    if not puede: mas=f'<span aria-disabled="true" style="min-height: 48px; text-align: right; display: flex; flex-direction: column; justify-content: center"><span style="font-size: 15px; line-height: 1.3; font-weight: 600; color: {GRN}; opacity: 0.5">+ Cliente nuevo</span><span style="font-size: 14px; line-height: 1.3; color: {MUT}">Necesita internet</span></span>'
    return f'<div style="margin: -6px 0; display: flex; align-items: center; justify-content: space-between; gap: 10px"><h2 style="margin: 0; font-size: 17px; font-weight: 600">¿A quién le fías?</h2>{mas}</div>'
fiar=btn("Fiar S/ 17.00 a Sra. Carmen","ListoF.dc.html",st="font-size: 16px")
nadie=apagado(btn("Elige a quién le fías","FiarNadie.dc.html"))
de_ayer=nota("Sin internet. Deudas de ayer, 6:40&nbsp;p.&nbsp;m.","offline")
cab=top("Cobrar","VentaC.dc.html")+cobrar("S/ 17.00")+h2("¿Cómo paga?")
def cobro(clave,cuerpo,boton,bajo=False,gap=12): screen(clave,'Fiar',cab+(medios_bajo if bajo else medios)+cuerpo,gap=gap,over=foot(boton),tam=CHICO if bajo else (W,H))
cobro('FiarB',a_quien()+gente(carmen(True),julio,lucia),fiar)
cobro('FiarNadie',a_quien()+gente(carmen(False),julio,lucia),nadie)
cobro('FiarSinInternet',a_quien(False)+de_ayer+gente(carmen(True),julio),fiar)
sin_nadie=f'<div role="status" style="{CARD}; padding: 18px; display: flex; flex-direction: column; gap: 14px"><p style="margin: 0; font-size: 16px; line-height: 1.5">Todavía no tienes clientes. Agrega al primero.</p>{ghost("Agregar cliente","ClienteNuevo.dc.html","plus",st="background: #d6eee4; border-color: #d6eee4")}</div>'
cobro('FiarSinClientes',a_quien()+sin_nadie,nadie)
cobro('FiarChico',a_quien()+gente(carmen(True),julio),fiar,True,10)
cobro('FiarChicoSinInternet',a_quien(False)+de_ayer.replace('padding: 12px 16px','padding: 8px 14px')+gente(carmen(True),julio),fiar,True,8)

# 07c La hoja «¿A quién le fías?»
def halla(l,nombre,debe): return f'<button type="button" style="min-height: 60px; padding: 6px 8px; border: 0; border-radius: 16px; background: transparent; color: {INK}; font: inherit; text-align: left; display: flex; align-items: center; gap: 12px">{inicial(l)}<span style="flex: 1; font-size: 16px; line-height: 1.35; font-weight: 600">{nombre}<span style="display: block; font-size: 14px; font-weight: 400; color: {MUT}">{debe}</span></span></button>'
def buscando(texto): return search("Buscar cliente").replace('placeholder="Buscar cliente"',f'value="{texto}"')
teclas=lambda filas_: f'<div aria-hidden="true" style="position: absolute; left: 0; right: 0; bottom: 0; height: 270px; box-sizing: border-box; padding: 12px 6px; background: #dfe5e2; display: flex; flex-direction: column; gap: 10px">'+''.join(f'<div style="display: flex; justify-content: center; gap: 6px">{"".join(f"""<span style="width: {a}px; height: 46px; border-radius: 6px; background: #ffffff; box-shadow: 0 1px 1px rgba(0,0,0,0.25); font-size: 20px; display: flex; align-items: center; justify-content: center">{t}</span>""" for t,a in f)}</div>' for f in filas_)+'</div>'
letras=teclas([[(c,31) for c in "qwertyuiop"],[(c,31) for c in "asdfghjklñ"],[(c,31) for c in "zxcvbnm"]+[("⌫",50)],[("?123",56),("",190),("Buscar",80)]]).replace('font-size: 20px; display: flex; align-items: center; justify-content: center">Buscar','font-size: 14px; display: flex; align-items: center; justify-content: center">Buscar').replace('font-size: 20px; display: flex; align-items: center; justify-content: center">?123','font-size: 14px; display: flex; align-items: center; justify-content: center">?123')
detras=cab+medios+a_quien()+gente(carmen(False),julio,lucia)
def hoja_clientes(clave,texto,dentro):
    h=f'<div aria-hidden="true" style="position: absolute; inset: 0; background: rgba(14,42,34,0.45)"></div><section role="dialog" aria-label="¿A quién le fías?" style="position: absolute; left: 0; right: 0; top: 60px; bottom: 0; box-sizing: border-box; padding: 20px 20px 280px; border-radius: 30px 30px 0 0; background: linear-gradient(160deg, #e3f3ec, #fbf0e5); display: flex; flex-direction: column; gap: 14px"><div style="display: flex; align-items: center; justify-content: space-between"><h2 style="margin: 0; font-size: 21px; font-weight: 600">¿A quién le fías?</h2>{rnd("close","Cerrar","FiarB.dc.html")}</div>{buscando(texto)}{dentro}</section>{letras}'
    screen(clave,'Buscar cliente',detras,gap=12,over=h)
hoja_clientes('BuscarCliente','car',f'<div style="{CARD}; padding: 6px; display: flex; flex-direction: column; gap: 2px">{halla("C","Sra. Carmen","Ya debe S/&nbsp;12.50 · cel. termina en 321")}{halla("C","Sra. Carmen","Sin deuda · sin celular")}{halla("C","Carlos del 302","Ya debe S/&nbsp;5.00")}</div>')
hoja_clientes('BuscarClienteNada','juana',f'<p role="status" style="margin: 6px 4px 0; font-size: 17px; line-height: 1.45; font-weight: 500">No encuentro a «juana».</p>{btn("Agregar cliente nuevo","ClienteNuevo.dc.html")}')

# 28 Cliente nuevo y corregir
def formulario(clave,titulo,nombre='',celular='',arriba_='',aviso_='',boton="Guardar cliente",listo_=True,tam=(W,H),teclado='',vuelve="FiarB.dc.html"):
    campos=f'<div style="display: flex; flex-direction: column; gap: 6px">{field("¿Cómo se llama?",nombre)}{hint("Como tú le dices: Sra. Carmen, Don Julio del 302.")}</div><div style="display: flex; flex-direction: column; gap: 6px">{field("Celular (opcional)",celular)}{hint("Solo si te lo dio.")}</div>'
    if tam==CHICO: campos=f'<div style="display: flex; flex-direction: column; gap: 10px">{field("¿Cómo se llama?",nombre)}{field("Celular (opcional)",celular)}</div>'  # sin las ayudas: con el teclado no caben
    b=btn(boton,"FiarB.dc.html"); b=b if listo_ else apagado(b)
    pie=f'<div style="position: absolute; left: 20px; right: 20px; bottom: {250 if teclado else 20}px; display: flex; flex-direction: column; gap: 10px">{aviso_}{b}</div>'
    screen(clave,titulo,top(titulo,vuelve)+arriba_+campos,gap=10 if tam==CHICO else 18,over=pie+teclado,tam=tam)
def con_boton(texto,boton): return f'<div role="alert" style="padding: 12px 16px; border-radius: 16px; background: #fbe0d6; color: #94280f; font-size: 15px; line-height: 1.45">{texto}<a href="FiarB.dc.html" style="margin-top: 10px; min-height: 48px; border-radius: 24px; background: #ffffff; color: #94280f; font-size: 16px; font-weight: 600; text-decoration: none; display: flex; align-items: center; justify-content: center">{boton}</a></div>'
formulario('ClienteNuevo','Cliente nuevo')
formulario('ClienteRepetido','Cliente nuevo','sra carmen',aviso_=con_boton("Ya tienes a «Sra. Carmen». Si es otra persona, escribe algo que la distinga, como «Sra. Carmen del 302».","Elegir a Sra. Carmen"))
formulario('ClienteSinInternet','Cliente nuevo','Doña Rosa',arriba_=nota("Necesitas internet para guardar un cliente.","offline"),listo_=False)
formulario('ClienteCorregir','Corregir cliente','Sra. Carmen','987 654 321',boton="Guardar cambios",vuelve="Cuenta.dc.html")
numeros=teclas([[(c,82) for c in f] for f in ("123-","456 ","789⌫",",0. ")]).replace('height: 270px','height: 236px')
formulario('ClienteChico','Cliente nuevo','Doña Rosa','98765',aviso_=aviso("Escribe un celular de 9 números que empiece en 9, o déjalo vacío.").replace('padding: 12px 16px','padding: 8px 14px; line-height: 1.35'),tam=CHICO,teclado=numeros)

# 08f Venta lista, fiada
le_fiaste=f'<div style="{CARD}; border-radius: 26px; padding: 18px 20px; display: flex; flex-direction: column; align-items: center; text-align: center"><span style="font-size: 16px; line-height: 1.4; color: {MUT}">Le fiaste a <strong style="font-weight: 600; color: {INK}">Sra. Carmen</strong></span><strong style="font-size: 56px; line-height: 1.2; font-weight: 700; color: {GRN}">S/ 17.00</strong></div>'
debe_ahora=filas(("4 productos","S/ 17.00"),("Ahora debe",f'<strong style="font-weight: 600">S/ 29.50</strong>'),("Hora","10:42 a. m."))
pie_f=btn("Nueva venta","EscanearF.dc.html")+f'<div style="display: grid; grid-template-columns: 1fr 1fr; gap: 10px">{boton_imprimir}{ghost("Ir al inicio","InicioG.dc.html")}</div>'
screen('ListoF','Venta lista',listo+le_fiaste+debe_ahora,gap=16,over=foot(pie_f))
guardada=nota("Guardada en tu celular. Se enviará sola cuando haya internet y la app esté abierta.","offline")
screen('ListoFChico','Venta lista',sello+le_fiaste.replace('padding: 18px 20px','padding: 10px 16px').replace('font-size: 56px','font-size: 44px')+guardada+debe_ahora,gap=10,over=foot(pie_f),tam=CHICO)

# 14b Fiados
titulo=f'<header style="display: flex; align-items: center; justify-content: space-between"><h1 style="margin: 0; font-size: 26px; font-weight: 700">Fiados</h1><a href="ClienteNuevo.dc.html" aria-label="Agregar cliente" style="width: 48px; height: 48px; border-radius: 50%; background: {GB}; display: flex; align-items: center; justify-content: center">{ic("plus",22,"#ffffff",2.4)}</a></header>'
def te_deben(suma,cuantos): return hero("Te deben en total",suma,"libreta").replace('</section>',f'<span style="position: absolute; left: 20px; bottom: 16px; font-size: 15px">{cuantos}</span></section>',1).replace('padding: 22px 20px','padding: 14px 20px')
def cliente(l,nombre,vez,derecha): return f'<a href="Cuenta.dc.html" style="{CARD}; padding: 10px 14px 10px 10px; display: flex; align-items: center; gap: 12px; color: {INK}; text-decoration: none">{inicial(l,52)}<span style="flex: 1; min-width: 0; font-size: 16px; font-weight: 600">{nombre}<span style="display: block; font-size: 14px; font-weight: 400; color: {MUT}">{vez}</span></span>{derecha}{ic("next",18,MUT)}</a>'
al_dia=tagb("Al día","#d6eee4","#0a5a41").replace('font-size: 13px','font-size: 14px')
los_cuatro=cliente("C","Sra. Carmen","Última vez: hoy",price("S/ 29.50",RED))+cliente("J","Don Julio","Última vez: ayer",price("S/ 8.50",RED))+cliente("M","Marco","Hace 5 días",price("S/ 8.20",RED))+cliente("L","Lucía","No debe nada",al_dia)
total=te_deben("S/ 46.20","3 clientes te deben")
screen('FiadosB','Fiados',titulo+total+search("Buscar cliente")+h2("Clientes")+los_cuatro,gap=13,over=barra("Fiados"))
screen('FiadosSinInternet','Fiados',titulo+total+nota("Sin internet. Deudas de ayer, 6:40&nbsp;p.&nbsp;m.","offline")+que_abre("Falta enviar 1 fiado de S/&nbsp;17.00. Ya está en esta suma.","save")+search("Buscar cliente")+h2("Clientes")+los_cuatro,gap=12,over=barra("Fiados"))
screen('FiadosVacia','Fiados',titulo+f'<div style="padding: 60px 10px 0; display: flex; flex-direction: column; align-items: center; gap: 18px; text-align: center">{im("libreta",150,"filter: drop-shadow(0 16px 16px rgba(60,50,30,0.2))")}<p role="status" style="margin: 0; font-size: 20px; line-height: 1.4; font-weight: 600">Todavía no tienes clientes. Cuando le fíes a alguien, lo verás aquí.</p>{btn("Agregar cliente","ClienteNuevo.dc.html",st="align-self: stretch")}</div>',gap=13,over=barra("Fiados"))

# 15b Cuenta. Sin «Registrar pago» (011) ni WhatsApp (012)
def quien(l,nombre,celular,debe): return f'<div style="{CARD}; border-radius: 26px; padding: 18px; display: flex; flex-direction: column; align-items: center; text-align: center">{inicial(l,78)}<strong style="margin-top: 8px; font-size: 20px; line-height: 1.35; font-weight: 600">{nombre}</strong>{f"""<span style="font-size: 15px; color: {MUT}">{celular}</span>""" if celular else ""}{debe}</div>'
te_debe=f'<span style="padding-top: 8px; font-size: 15px; color: {MUT}">Te debe</span><strong style="font-size: 42px; line-height: 1.2; font-weight: 700">S/ 29.50</strong>'
def movimiento(cuando_,monto,envia=False): return f'<a href="VentaFiada.dc.html" style="padding: 11px 4px; color: {INK}; text-decoration: none; display: flex; align-items: center; gap: 12px"><span style="width: 40px; height: 40px; flex: none; border-radius: 50%; background: #fbe3d6; display: flex; align-items: center; justify-content: center">{ic("cart",19,RED,2.2)}</span><span style="flex: 1; font-size: 15px; font-weight: 600">Se llevó fiado<span style="display: block; font-size: 14px; font-weight: {600 if envia else 400}; color: {GRN if envia else MUT}">{cuando_}</span></span>{price(monto)}{ic("next",18,MUT)}</a>'
movs=lambda *m: f'<div style="{CARD}; padding: 4px 12px">{"".join(m)}</div>'
lapiz=lambda n: rnd("edit",f"Corregir a {n}","ClienteCorregir.dc.html",48)
cab_c=lambda n="Sra. Carmen": top("Cuenta","FiadosB.dc.html",lapiz(n) if n else '')
screen('Cuenta','Cuenta',cab_c()+quien("C","Sra. Carmen","987 654 321",te_debe)+h2("Movimientos")+movs(movimiento("Hoy, 10:42 a. m.","S/ 17.00"),movimiento("Ayer, 6:15 p. m.","S/ 4.50"),movimiento("18 de diciembre, 9:30&nbsp;a.&nbsp;m.","S/ 8.00")),gap=14,over=barra("Fiados"))
screen('CuentaSinInternet','Cuenta',cab_c()+de_ayer+quien("C","Sra. Carmen","987 654 321",te_debe)+h2("Movimientos")+movs(movimiento("Por enviar","S/ 17.00",True))+f'<div style="padding: 0 6px">{hint("Para ver sus movimientos necesitas internet.")}</div>',gap=14,over=barra("Fiados"))
screen('CuentaAlDia','Cuenta',cab_c("Lucía")+quien("L","Lucía","",f'<span style="padding-top: 10px; font-size: 22px; line-height: 1.35; font-weight: 700; color: {GRN}">No te debe nada.</span>')+h2("Movimientos")+f'<div style="padding: 0 6px">{hint("Todavía no le has fiado.")}</div>',gap=14,over=barra("Fiados"))
screen('CuentaNoExiste','Cuenta',cab_c('')+f'<div style="padding: 60px 10px 0; display: flex; flex-direction: column; align-items: center; gap: 18px; text-align: center">{im("libreta",150,"filter: drop-shadow(0 16px 16px rgba(60,50,30,0.2))")}<p role="status" style="margin: 0; font-size: 20px; line-height: 1.4; font-weight: 600">Ese cliente no está en tu bodega.</p>{btn("Ver mis fiados","FiadosB.dc.html",st="align-self: stretch")}</div>',gap=14,over=barra("Fiados"))

# 26c Venta · 02g Inicio · 24b Ventas por enviar
fiaste=f'<div style="{CARD}; border-radius: 24px; padding: 14px 20px; display: flex; flex-direction: column; align-items: center"><span style="font-size: 16px; color: {MUT}">Fiaste</span><strong style="font-size: 44px; line-height: 1.2; font-weight: 700">S/ 17.00</strong></div>'
no_se_anula=f'<p style="margin: 0; padding: 0 6px; font-size: 15px; line-height: 1.45; text-align: center; color: {MUT}">Una venta fiada todavía no se puede anular. Anótalo en tu cuaderno.</p>'
screen('VentaFiada','Venta',arriba+cuando("hoy, 10:42 a. m.")+fiaste+co01+filas(("Fiado a","Sra. Carmen")),gap=14,over=foot(boton_imprimir+no_se_anula))
ultima=f'''<a href="Ventas.dc.html" aria-label="Última venta, S/ 17.00, fiada. Ver ventas" style="position: relative; display: block; height: 148px; box-sizing: border-box; padding: 16px 18px; border-radius: 22px; overflow: hidden; color: {INK}; text-decoration: none; background: linear-gradient(115deg, #cdeadf 0%, #e6f2ea 55%, #fbe3d2 100%); border: 1px solid rgba(255,255,255,0.9); box-shadow: 0 8px 22px rgba(31,84,68,0.08)"><p style="margin: 0; font-size: 14px">Última venta · 10:42 a. m.</p><p style="margin: 0; font-size: 31px; line-height: 1.25; font-weight: 700">S/ 17.00</p><p style="margin: 2px 0 0; font-size: 15px; font-weight: 600; color: {GRN}">Fiado</p><p style="margin: 6px 0 0; font-size: 15px; font-weight: 600; color: {GRN}; display: flex; align-items: center; gap: 4px">Ver ventas {ic("next",17,GRN,2.4)}</p>
<span aria-hidden="true">{im("lechuga",62,"position: absolute; right: 74px; top: 20px; transform: rotate(-12deg)")}{im("baguette",70,"position: absolute; right: 4px; top: 14px; transform: rotate(-28deg)")}{im("canasta",112,"position: absolute; right: 16px; top: 34px")}</span></a>'''
screen('InicioG','Inicio',f'''{saludo}{search("Buscar por nombre o código")}{ultima}
{h2("Sin código de barras",f'<span style="font-size: 14px; color: {MUT}">Toca para agregar</span>')}
<div style="display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 16px 8px">{"".join(suelto(*p) for p in sueltos)}</div>''',gap=16,over=foot(ver,74)+barra("Inicio"))
screen('PorEnviarFiado','Ventas por enviar',f'''{volver}{faltan("Faltan enviar 2 ventas","S/ 21.50")}{por_enviar("hoy, 10:42 a. m. · 4 productos","S/ 17.00 · Fiado a Sra. Carmen",lineas(("1 × Leche Gloria 400 g","S/ 4.50"),("3 × Gaseosa 500 ml","S/ 9.00"),("5 × Pan francés","S/ 1.50"),("0.571 kg · Papa amarilla","S/ 2.00")))}{por_enviar("hoy, 10:50 a. m. · 1 producto","S/ 4.50 · Efectivo")}{no_borres}''',gap=12)
