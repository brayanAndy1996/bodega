"""Spec 011: pagos de fiados, saldo a favor y anular lo fiado. Por revisar por el usuario. Los nombres son inventados."""
from kit import *
from aprobadas import field, hint, price
from spec_003 import aviso
from spec_006 import cobrar, filas, listo, nota
from spec_007 import apagado, que_abre
from spec_009 import arriba, co01, cuando, no_deshace, rojo_texto
from spec_010 import (barra, boton_imprimir, cab_c, cliente, de_ayer, fiaste, gente, guardada, halla, hoja_clientes, inicial, julio, le_fiaste,
    medios, a_quien, movs, numeros, persona, quien, redondel, sello, te_debe, titulo, total)

s=lambda monto: f'S/&nbsp;{monto}'
negrita=lambda t: f'<strong style="font-weight: 600">{t}</strong>'
# Una frase entera como fila: «Quedará en cero», «Tiene S/ 3.00 a favor»
frase=lambda t,c=GRN: f'<strong style="font-size: 16px; line-height: 1.4; font-weight: 600; color: {c}">{t}</strong>'
def tarjeta_de(*dentro): return f'<div style="{CARD}; padding: 16px 18px; display: flex; flex-direction: column; gap: 9px">{"".join(dentro)}</div>'
def par(a,b,fuerte=False): return f'<div style="display: flex; justify-content: space-between; gap: 10px; font-size: {16 if fuerte else 15}px; font-weight: {600 if fuerte else 400}; color: {INK if fuerte else MUT}"><span>{a}</span><span style="white-space: nowrap; color: {INK}">{b}</span></div>'

# 15c Cuenta, con pagos
def mov(que,cuando_,monto,extra='',pago=False,anulado=False):
    fondo,tono,icono=("#d6eee4",GRN,"check") if pago else ("#fbe3d6",RED,"cart")
    if anulado: fondo,tono="rgba(21,51,43,0.08)",MUT
    c=MUT if anulado else INK
    valor=f'<span style="font-size: 16px; font-weight: 600; white-space: nowrap; color: {MUT}; text-decoration: line-through">{monto}</span>' if anulado else price(monto,GRN if pago else INK)
    detalle=f'<span style="display: block; font-size: 14px; font-weight: 400; color: {MUT}">{"Anulado" if anulado else cuando_}</span>'+(f'<span style="display: block; font-size: 14px; font-weight: 400; white-space: nowrap; color: {MUT}">{extra}</span>' if extra else '')
    etiqueta=f' aria-label="{"Pago" if pago else "Fiado"} anulado, {monto.replace("− ","")}"' if anulado else ''
    return f'<a href="{"Pago" if pago else "FiadaH"}.dc.html"{etiqueta} style="padding: 11px 4px; color: {c}; text-decoration: none; display: flex; align-items: center; gap: 12px"><span style="width: 40px; height: 40px; flex: none; border-radius: 50%; background: {fondo}; display: flex; align-items: center; justify-content: center">{ic(icono,19,tono,2.2)}</span><span style="flex: 1; min-width: 0; font-size: 15px; line-height: 1.4; font-weight: 600">{que}{detalle}</span><span style="{"padding-bottom: 20px; " if extra else ""}display: flex; align-items: center; gap: 12px">{valor}{ic("next",18,MUT)}</span></a>'
fio=lambda cuando_,monto,**k: mov("Se llevó fiado",cuando_,monto,**k)
pago=lambda cuando_,monto,como="en efectivo",**k: mov(f"Pagó {como}",cuando_,f"− {monto}",pago=True,**k)
registrar=btn("Registrar pago","Pagar.dc.html")
debe=lambda monto: te_debe.replace("S/ 29.50",monto)
a_favor=f'<span style="padding-top: 8px; font-size: 15px; color: {MUT}">Tiene a favor</span><strong style="font-size: 42px; line-height: 1.2; font-weight: 700; color: {GRN}">S/ 10.00</strong><span style="padding-top: 4px; font-size: 15px; line-height: 1.45">Se descuenta solo en su próximo fiado.</span>'
def cuenta(clave,nombre,cuerpo): screen(clave,'Cuenta',cab_c(nombre)+cuerpo,gap=14,over=barra("Fiados"))
carmen=quien("C","Sra. Carmen","987 654 321",te_debe)
de_carmen=movs(fio("Hoy, 10:42 a. m.","S/ 17.00"),pago("Ayer, 6:15 p. m.","S/ 10.00"),fio("18 de diciembre, 9:30&nbsp;a.&nbsp;m.","S/ 22.50"))
cuenta('CuentaPago',"Sra. Carmen",carmen+registrar+h2("Movimientos")+de_carmen)
cuenta('CuentaAFavor',"Lucía",quien("L","Lucía","",a_favor)+h2("Movimientos")+movs(pago("Hoy, 10:50 a. m.","S/ 10.00"),fio("","S/ 17.00",anulado=True)))
en_cero=f'<span style="padding-top: 10px; font-size: 22px; line-height: 1.35; font-weight: 700; color: {GRN}">No te debe nada.</span>'
cuenta('CuentaRedondeo',"Don Julio",quien("J","Don Julio","",en_cero)+h2("Movimientos")+movs(pago("Ayer, 6:15 p. m.","S/ 8.50",extra="más S/&nbsp;0.07 de redondeo"),pago("","S/ 5.00","con Yape&nbsp;o&nbsp;Plin",anulado=True),fio("18 de diciembre, 9:30&nbsp;a.&nbsp;m.","S/ 8.57"),fio("","S/ 4.50",anulado=True)))
cuenta('CuentaAnulado',"Don Julio",quien("J","Don Julio","",debe("S/ 8.57"))+registrar+nota(f"Pago anulado. Ahora debe {s('8.57')}.","check")+h2("Movimientos")+movs(pago("","S/ 8.50",anulado=True),fio("18 de diciembre, 9:30&nbsp;a.&nbsp;m.","S/ 8.57")))
sin_registrar=f'<div style="display: flex; flex-direction: column; gap: 6px; text-align: center">{apagado(registrar)}{hint("Necesita internet")}</div>'
# El pago sin confirmar va primero: en un celular bajo quedaría detrás de la barra
cuenta('CuentaEnDuda',"Sra. Carmen",que_abre(f"No sabemos si se anotó el pago de {s('10.00')}. Toca para terminar.","bell","PagarSinRespuesta")+de_ayer+carmen+sin_registrar+h2("Movimientos")+f'<div style="padding: 0 6px">{hint("Para ver sus movimientos necesitas internet.")}</div>')

# 29 Registrar pago
def debe_ahora(l,nombre,monto): return f'<div style="{CARD}; padding: 10px 16px 10px 10px; display: flex; align-items: center; gap: 12px">{inicial(l)}<strong style="flex: 1; min-width: 0; font-size: 17px; line-height: 1.35; font-weight: 600">{nombre}</strong><span style="text-align: right"><span style="display: block; font-size: 14px; line-height: 1.3; color: {MUT}">Te debe</span><strong style="font-size: 21px; line-height: 1.25; font-weight: 700; white-space: nowrap">{monto}</strong></span></div>'
def medio(i,n,on): return f'<button type="button" role="radio" aria-checked="{"true" if on else "false"}" style="position: relative; min-height: 64px; padding: 6px 2px; border: 0; border-radius: 16px; background: {"#ffffff" if on else "transparent"}; color: {INK}; font: inherit; font-size: 15px; font-weight: {600 if on else 500}; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px">{im(i,32)}<span style="white-space: nowrap">{n}</span><span aria-hidden="true" style="position: absolute; top: 3px; right: 6px; transform: scale(0.85)">{redondel(on)}</span></button>'
def como(k=0): return h2("¿Cómo te paga?")+f'<div role="radiogroup" aria-label="¿Cómo te paga?" style="{CARD}; padding: 5px; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 2px">{"".join(medio(i,n,j==k) for j,(i,n) in enumerate([("billete","Efectivo"),("celular","Yape / Plin"),("tarjeta","Tarjeta")]))}</div>'
def todo(monto,on=False): return f'<button type="button" aria-pressed="{"true" if on else "false"}" style="min-height: 56px; border-radius: 28px; border: 1px solid #ffffff; background: {GB if on else "rgba(255,255,255,0.85)"}; color: {"#ffffff" if on else GRN}; font: inherit; font-size: 18px; font-weight: 600; display: flex; align-items: center; justify-content: center; gap: 10px">{ic("check",20,"#ffffff",2.8) if on else ""}Todo: {monto}</button>'
def cuanto(atajo,elegido=False,escrito=''): return h2("¿Cuánto te paga?")+todo(atajo,elegido)+field("o escribe una parte",escrito,"S/",big=True).replace('type="text"','type="text" inputmode="decimal"').replace('padding: 0 16px 0 16px; border-radius: 16px; background: rgba(255,255,255,0.9); border: 1px solid #ffffff',f'padding: 0 16px 0 16px; border-radius: 16px; background: #ffffff; border: {"2px solid "+GRN if escrito else "1px solid #ffffff"}')
quedara=lambda monto: par("Quedará debiendo",monto,True)
en_pie=lambda boton,aviso_='': foot(aviso_+boton)
anotar=lambda monto: btn(f"Anotar pago de {monto}","PagoAnotado.dc.html")
elige=apagado(btn("Elige cuánto te paga","Pagar.dc.html"))
cab_p=top("Registrar pago","CuentaPago.dc.html")
def pagar(clave,cuerpo,pie_): screen(clave,'Registrar pago',cab_p+cuerpo,gap=14,over=pie_)
de_c=debe_ahora("C","Sra. Carmen","S/ 29.50")
pagar('Pagar',de_c+como()+cuanto("S/ 29.50"),en_pie(elige))
todo_julio=debe_ahora("J","Don Julio","S/ 8.57")+como()+cuanto("S/ 8.50",True)+tarjeta_de(par("Redondeo","− S/ 0.07"),frase("Quedará en cero",INK))
pagar('PagarTodo',todo_julio,en_pie(anotar("S/ 8.50")))
# En un celular bajo todo va más junto: «Quedará en cero» se lee sin desplazar
bajito=lambda t: t.replace('padding: 16px 18px','padding: 10px 18px').replace('gap: 9px','gap: 4px')
screen('PagarTodoChico','Registrar pago',cab_p+bajito(todo_julio),gap=8,over=en_pie(anotar("S/ 8.50")),tam=CHICO)
una_parte=tarjeta_de(quedara("S/ 19.50"))
pagar('PagarParte',de_c+como()+cuanto("S/ 29.50",escrito="10.00")+una_parte,en_pie(anotar("S/ 10.00")))
de_mas=cuanto("S/ 22.50",escrito="50.00")
dale=aviso(f"Debe {s('22.50')}. Si te dio {s('50.00')}, dale {s('27.50')} de vuelto y toca «Todo».")
pagar('PagarDeMas',debe_ahora("C","Sra. Carmen","S/ 22.50")+como()+de_mas,en_pie(elige,dale))
pagar('PagarFaltaEnviar',de_c+como()+cuanto("S/ 12.50"),en_pie(elige,nota(f"Falta enviar {s('17.00')} que se llevó. Por ahora puedes anotar hasta {s('12.50')}.","save")))
pagar('PagarSinRespuesta',de_c+como()+cuanto("S/ 29.50",escrito="10.00")+una_parte,en_pie(anotar("S/ 10.00"),aviso("No hay conexión con el servidor. Toca el botón otra vez: no se anota dos veces.")))
# Con el teclado abierto: la persona y los medios quedan arriba, al desplazar
con_teclado=lambda boton,aviso_='': f'<div style="position: absolute; left: 20px; right: 20px; bottom: 246px; display: flex; flex-direction: column; gap: 8px">{aviso_}{boton}</div>{numeros}'
screen('PagarChico','Registrar pago',cab_p+cuanto("S/ 29.50",escrito="10.00")+una_parte.replace('padding: 16px 18px','padding: 11px 18px'),gap=9,over=con_teclado(anotar("S/ 10.00")),tam=CHICO)
screen('PagarDeMasChico','Registrar pago',cab_p+de_mas,gap=8,over=con_teclado(elige,dale.replace('padding: 12px 16px','padding: 8px 14px')),tam=CHICO)
def anotado(clave,nombre,monto,*lineas_):
    te_pago=le_fiaste.replace("Le fiaste a ","").replace("Sra. Carmen</strong>",f"{nombre}</strong> te pagó").replace("S/ 17.00",monto)
    screen(clave,'Registrar pago',listo.replace("Venta registrada","Pago anotado")+te_pago+tarjeta_de(*lineas_),gap=16,over=foot(btn("Listo","CuentaPago.dc.html")))
anotado('PagoAnotado',"Sra. Carmen","S/ 10.00",par("En efectivo","S/ 10.00"),par("Ahora debe","S/ 19.50",True))
anotado('PagoAnotadoTodo',"Don Julio","S/ 8.50",par("En efectivo","S/ 8.50"),par("Redondeo","− S/ 0.07"),frase("Ya no te debe nada"))

# 30 Pago: la hoja sobre «Cuenta»
def hoja_pago(clave,detras,monto,detalle,pie_,tachado=False):
    raya=f"color: {MUT}; text-decoration: line-through" if tachado else ""
    h=f'<div aria-hidden="true" style="position: absolute; inset: 0; background: rgba(14,42,34,0.45)"></div><section role="dialog" aria-label="Pago" style="position: absolute; left: 0; right: 0; bottom: 0; box-sizing: border-box; padding: 20px 20px 20px; border-radius: 30px 30px 0 0; background: linear-gradient(160deg, #e3f3ec, #fbf0e5); display: flex; flex-direction: column; gap: 12px"><div style="display: flex; align-items: center; justify-content: space-between"><h2 style="margin: 0; font-size: 21px; font-weight: 600">Pago</h2>{rnd("close","Cerrar","CuentaPago.dc.html",48)}</div><div style="display: flex; flex-direction: column; align-items: center; text-align: center"><strong style="font-size: 44px; line-height: 1.2; font-weight: 700; {raya}">{monto}</strong>{detalle}</div>{pie_}</section>'
    screen(clave,'Cuenta',detras,gap=14,over=barra("Fiados")+h)
renglon=lambda t,c=MUT: f'<span style="font-size: 16px; line-height: 1.5; color: {c}">{t}</span>'
tras_c=cab_c("Sra. Carmen")+carmen+registrar+h2("Movimientos")+de_carmen
# «Anular pago» va en medio del lugar que después ocupa «No»: dos toques rápidos no anulan.
hoja_pago('Pago',tras_c,"S/ 10.00",renglon("En efectivo · ayer, 6:15 p. m."),rojo_texto("Anular pago","PagoPregunta.dc.html","margin: 14px 0 4px"))
tras_j=cab_c("Don Julio")+quien("J","Don Julio","",en_cero)+h2("Movimientos")+movs(pago("Ayer, 6:15 p. m.","S/ 8.50",extra="más S/&nbsp;0.07 de redondeo"),fio("18 de diciembre, 9:30&nbsp;a.&nbsp;m.","S/ 8.57"))
de_julio=renglon("En efectivo · ayer, 6:15 p. m.")+renglon(f"más {s('0.07')} de redondeo")
def pregunta(que,dinero,avisos,no):
    si=f'<button type="button" style="min-height: 56px; border-radius: 28px; border: 1.5px solid {RED}; background: #ffffff; color: {RED}; font: inherit; font-size: 17px; font-weight: 600">Sí, anular</button>'
    return f'<h2 style="margin: 0; font-size: 22px; line-height: 1.3; font-weight: 700; text-align: center">{que}</h2><div style="{CARD}; background: #ffffff; padding: 14px 18px; text-align: center; font-size: 17px; line-height: 1.45; text-wrap: balance">{dinero}</div><div style="padding: 0 4px; display: flex; flex-direction: column; gap: 8px; font-size: 15px; line-height: 1.45">{"".join(f"<span>{a}</span>" for a in avisos)}</div>{si}{btn("No",no,False)}'
vuelven=f'Vuelven<strong style="display: block; font-size: 34px; line-height: 1.25; font-weight: 700">S/ 8.57</strong>a su deuda.'
hoja_pago('PagoPregunta',tras_j,"S/ 8.50",de_julio,pregunta("¿Anular este pago?",vuelven,["Hazlo solo si se anotó mal. No se puede deshacer."],"Pago.dc.html"))
tras_a=cab_c("Don Julio")+quien("J","Don Julio","",debe("S/ 8.57"))+registrar+h2("Movimientos")+movs(pago("","S/ 8.50",anulado=True),fio("18 de diciembre, 9:30&nbsp;a.&nbsp;m.","S/ 8.57"))
caja_gris=lambda titulo_,texto='': f'<div role="status" style="padding: 14px 18px; border-radius: 20px; background: rgba(21,51,43,0.08); font-size: 16px; line-height: 1.5">{negrita(titulo_)}{f"<br>{texto}" if texto else ""}</div>'
hoja_pago('PagoAnulado',tras_a,"S/ 8.50",renglon("En efectivo · ayer, 6:15 p. m."),caja_gris("Anulado hoy, 11:05 a. m.").replace('style="padding','style="margin-bottom: 8px; text-align: center; padding'),True)

# 26d Venta fiada: se anula sin devolver dinero
hoy=cuando("hoy, 10:42 a. m.")
fiado_a=par("Fiado a",f'<span style="color: {INK}">Lucía</span>')
normal=arriba+hoy+fiaste+co01+tarjeta_de(fiado_a)
tachado=fiaste.replace('font-weight: 700">',f'font-weight: 700; color: {MUT}; text-decoration: line-through">')
screen('FiadaH','Venta',normal,gap=14,over=foot(boton_imprimir+rojo_texto("Anular venta","FiadaPregunta.dc.html","margin-bottom: -10px")))
se_restan=f'Se restan <strong style="font-weight: 700">{s("17.00")}</strong> de lo que debe Lucía.<strong style="display: block; padding-top: 6px; font-size: 19px; font-weight: 700">No le devuelvas dinero.</strong>'
velo=f'<div aria-hidden="true" style="position: absolute; inset: 0; background: rgba(14,42,34,0.35)"></div>'
screen('FiadaPregunta','Venta',normal,gap=14,over=velo+f'<section role="alertdialog" aria-label="¿Anular esta venta?" style="position: absolute; left: 0; right: 0; bottom: 0; box-sizing: border-box; padding: 24px 20px 20px; border-radius: 30px 30px 0 0; background: linear-gradient(160deg, #e3f3ec, #fbf0e5); display: flex; flex-direction: column; gap: 12px">{pregunta("¿Anular esta venta?",se_restan,["Ya te pagó una parte: le quedará a favor para su próximo fiado.","Los productos vuelven al stock.",no_deshace],"FiadaH.dc.html")}</section>')
hecho=f'<div role="status" style="padding: 16px 18px; border-radius: 24px; background: {GB}; color: #ffffff; box-shadow: 0 10px 22px rgba(10,100,73,0.25); display: flex; flex-direction: column; align-items: center; gap: 6px; text-align: center; font-size: 16px; line-height: 1.45; text-wrap: balance"><span style="display: flex; align-items: center; gap: 10px; font-size: 18px; font-weight: 600">{ic("check",22,"#ffffff",2.8)}Venta anulada</span><span>Se restaron {s("17.00")} de lo que debía Lucía.</span><strong style="font-size: 19px; font-weight: 700">No le devuelvas dinero.</strong></div>'
screen('FiadaAnulada','Venta',arriba+hoy+hecho+tachado+co01+tarjeta_de(fiado_a,frase(f"Tiene {s('10.00')} a favor")),gap=14,over=foot(btn("Listo","Ventas.dc.html")+boton_imprimir))
screen('FiadaAntes','Venta',arriba+hoy+caja_gris("Anulada hoy, 11:05 a. m.",f"Se restaron {s('17.00')} de su deuda.")+tachado+co01+tarjeta_de(fiado_a),gap=14,over=foot(boton_imprimir))

# 08g Venta lista fiada, con «Anular venta»
def abajo(anular): return btn("Nueva venta","EscanearF.dc.html")+f'<div style="display: grid; grid-template-columns: 1fr 1fr; gap: 10px">{boton_imprimir}{ghost("Ir al inicio","InicioG.dc.html")}</div>'+anular
anular=rojo_texto("Anular venta","FiadaPregunta.dc.html","margin: -2px 0 -10px")
screen('ListoG','Venta lista',listo+le_fiaste.replace("Sra. Carmen","Lucía").replace("S/ 17.00","S/ 7.00")+tarjeta_de(par("2 productos","S/ 7.00"),frase(f"Tiene {s('3.00')} a favor"),par("Hora","10:42 a. m.")),gap=16,over=foot(abajo(anular)))
# En un celular bajo el visto va al lado del título: si no, «Ahora debe» queda tapado
sello_fila=f'<div style="display: flex; align-items: center; justify-content: center; gap: 12px"><div style="width: 48px; height: 48px; flex: none; border-radius: 50%; background: {GB}; display: flex; align-items: center; justify-content: center">{ic("check",28,"#ffffff",2.8)}</div><h1 role="status" style="margin: 0; font-size: 26px; line-height: 1.3; font-weight: 700">Venta registrada</h1></div>'
sin_anular=f'<div style="margin: -4px 0; text-align: center">{apagado(rojo_texto("Anular venta","FiadaPregunta.dc.html","margin-bottom: -12px"))}{hint("Necesita internet")}</div>'
screen('ListoGChico','Venta lista',sello_fila+le_fiaste.replace('padding: 18px 20px','padding: 8px 16px').replace('font-size: 56px','font-size: 40px')+guardada.replace('padding: 12px 16px','padding: 9px 14px')+filas(("4 productos","S/ 17.00"),("Ahora debe",negrita("S/ 29.50")),("Hora","10:42 a. m.")).replace('padding: 16px 18px','padding: 11px 18px').replace('gap: 9px','gap: 6px'),gap=9,over=foot(abajo(sin_anular)),tam=CHICO)

# 07d Cobrar y 07e su hoja · 14c Fiados: con saldo a favor
verde=lambda t: f'<span style="font-weight: 600; color: {GRN}">{t}</span>'
favor=verde("Tiene a favor S/&nbsp;10.00")
screen('FiarC','Fiar',top("Cobrar","VentaC.dc.html")+cobrar("S/ 7.00")+h2("¿Cómo paga?")+medios+a_quien()+gente(persona("L","Lucía",favor,True,f"Le quedarán {s('3.00')} a favor"),persona("C","Sra. Carmen","Ya debe S/&nbsp;12.50"),julio),gap=12,over=foot(btn("Fiar S/ 7.00 a Lucía","ListoG.dc.html",st="font-size: 16px")))
hoja_clientes('BuscarClienteC','lu',f'<div style="{CARD}; padding: 6px; display: flex; flex-direction: column; gap: 2px">{halla("L","Lucía",favor)}{halla("L","Luis del 201","Ya debe S/&nbsp;5.00")}</div>')
screen('FiadosC','Fiados',titulo+total+search("Buscar cliente")+h2("Clientes")+cliente("C","Sra. Carmen","Última vez: hoy",price("S/ 29.50",RED))+cliente("J","Don Julio","Última vez: ayer",price("S/ 8.50",RED))+cliente("M","Marco","Hace 5 días",price("S/ 8.20",RED))+cliente("L","Lucía","Tiene a favor",price("S/ 10.00",GRN)),gap=13,over=barra("Fiados"))
