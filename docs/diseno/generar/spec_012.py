"""Spec 012: enviar el detalle de una venta y recordar una deuda por WhatsApp. Por revisar por el usuario. Los nombres son inventados."""
from kit import *
from aprobadas import hint
from spec_006 import dale, filas, listo, nota
from spec_007 import apagado
from spec_009 import arriba, co01, cobraste, cuando, rojo_texto
from spec_010 import barra, boton_imprimir, cab_c, de_ayer, guardada, le_fiaste, movimiento, movs, quien, te_debe
from spec_011 import carmen, de_carmen, fio, negrita, registrar, s, sello_fila

# El globo de P8, no el logo de WhatsApp: es una marca
enviar=ghost("Enviar detalle por WhatsApp","#","chat")
recordar=ghost("Recordar por WhatsApp","#","chat")
no_abre=f'<div role="alert" style="padding: 12px 16px; border-radius: 16px; background: #fbe0d6; color: #94280f; font-size: 15px; line-height: 1.45"><strong style="display: block; font-weight: 600">No se pudo abrir WhatsApp.</strong>Revisa que esté instalado en este celular.</div>'
renglon=lambda t: f'<div style="padding: 0 6px; text-align: center; text-wrap: balance">{hint(t)}</div>'
pila=lambda *p,gap=6: f'<div style="display: flex; flex-direction: column; gap: {gap}px">{"".join(p)}</div>'
anular=rojo_texto("Anular venta","VentaPregunta.dc.html","margin: -2px 0 -10px")
# Una sola línea para los dos botones apagados
sin_los_dos=f'<div style="margin: -4px 0; text-align: center">{apagado(rojo_texto("Anular venta","VentaPregunta.dc.html","margin-bottom: -12px"))}{hint("WhatsApp y anular necesitan internet")}</div>'

# 08h Venta lista
nueva=btn("Nueva venta","EscanearF.dc.html")
fila_ancha=f'<div style="display: grid; grid-template-columns: 1fr 1fr; gap: 10px">{boton_imprimir}{ghost("Ir al inicio","InicioG.dc.html")}</div>'
pagado=filas(("4 productos","S/ 17.00"),("Pagó en efectivo","S/ 20.00"),("Hora","10:42 a. m."))
def lista(clave,fila_=fila_ancha,aviso_=''): screen(clave,'Venta lista',listo+dale("S/ 3.00")+pagado+aviso_,gap=14,over=foot(nueva+enviar+fila_+anular))
lista('ListoH')
lista('ListoSinTiquetera',ghost("Volver al inicio","InicioG.dc.html"))
# El visto sube un poco para que el recuadro no toque los botones
screen('ListoNoAbre','Venta lista',listo.replace('padding-top: 34px','padding-top: 0')+dale("S/ 3.00")+pagado+no_abre,gap=14,over=foot(nueva+enviar+fila_ancha+anular))
# En un celular bajo, los tres en una fila, con su dibujo encima
def chico(texto,icono,destino,lector=''): return f'<a href="{destino}"{f""" aria-label="{lector}" """ if lector else ""} style="min-height: 58px; box-sizing: border-box; padding: 6px 4px; border-radius: 20px; background: rgba(255,255,255,0.8); border: 1px solid #ffffff; color: {GRN}; font-size: 15px; line-height: 1.3; font-weight: 600; text-decoration: none; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px">{ic(icono,21,GRN)}<span style="white-space: nowrap">{texto}</span></a>'
por_whatsapp=chico("WhatsApp","chat","#","Enviar detalle por WhatsApp")
def tres(whatsapp): return f'<div style="display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px">{whatsapp}{chico("Imprimir","print","ListoE.dc.html")}{chico("Inicio","home","InicioG.dc.html","Ir al inicio")}</div>'
junto=lambda t: t.replace('padding: 18px 20px','padding: 8px 16px').replace('font-size: 56px','font-size: 40px')
juntas=lambda t: t.replace('padding: 16px 18px','padding: 11px 18px').replace('gap: 9px','gap: 6px')
screen('ListoHChico','Venta lista',sello_fila+junto(dale("S/ 3.00"))+juntas(pagado),gap=9,over=foot(nueva+tres(por_whatsapp)+anular),tam=CHICO)
screen('ListoHChicoFiada','Venta lista',sello_fila+junto(le_fiaste)+guardada.replace('padding: 12px 16px','padding: 9px 14px')+juntas(filas(("4 productos","S/ 17.00"),("Ahora debe",negrita("S/ 29.50")),("Hora","10:42 a. m."))),gap=9,over=foot(nueva+tres(apagado(por_whatsapp))+sin_los_dos),tam=CHICO)

# 26e Venta
una=cuando("hoy, 10:42 a. m.")+cobraste("S/ 17.00")+co01+filas(("Pagó en efectivo","S/ 20.00"),("Vuelto","S/ 3.00"))
screen('VentaWhatsapp','Venta',arriba+una,gap=14,over=foot(enviar+boton_imprimir+anular))
screen('VentaWhatsappSinInternet','Venta',arriba+una.replace('</p>','</p>'+nota("Necesitas internet para anular.","offline"),1),gap=14,over=foot(apagado(enviar)+boton_imprimir+sin_los_dos))

# 15d Cuenta
def cuenta(clave,cuerpo): screen(clave,'Cuenta',cab_c("Sra. Carmen")+cuerpo,gap=14,over=barra("Fiados"))
movimientos=h2("Movimientos")
# Con algo más arriba, dos movimientos: así ninguno queda detrás de la barra
dos=movs(fio("Hoy, 10:42 a. m.","S/ 17.00"),fio("Ayer, 6:15 p. m.","S/ 12.50"))
normal=carmen+registrar+recordar+movimientos+de_carmen
cuenta('CuentaRecordar',normal)
cuenta('CuentaSinCelular',quien("C","Sra. Carmen","",te_debe)+registrar+pila(apagado(recordar),renglon("Para recordarle, agrega su celular con el lápiz de arriba."))+movimientos+dos)
cuenta('CuentaFaltaEnviar',carmen+registrar+pila(recordar,renglon(f"El mensaje dirá {s('12.50')}: falta enviar {s('17.00')} que se llevó."))+movimientos+movs(movimiento("Por enviar","S/ 17.00",True),fio("Ayer, 6:15 p. m.","S/ 12.50")))
cuenta('CuentaRecordarSinInternet',de_ayer+carmen+apagado(registrar)+pila(apagado(recordar),renglon("Necesita internet"))+movimientos+f'<div style="padding: 0 6px">{hint("Para ver sus movimientos necesitas internet.")}</div>')
cuenta('CuentaNoAbre',carmen+registrar+recordar+no_abre+movimientos+dos)

# 31 ¿Recordarle ahora?: la hoja sobre «Cuenta»
def recordarle(clave,motivo,tam=(W,H)):
    ahora=ghost("Recordarle ahora","#",st=f"min-height: 56px; border-radius: 28px; border: 1.5px solid {GRN}; background: #ffffff; font-size: 17px")
    hoja=f'<div aria-hidden="true" style="position: absolute; inset: 0; background: rgba(14,42,34,0.45)"></div><section role="alertdialog" aria-label="¿Recordarle ahora?" style="position: absolute; left: 0; right: 0; bottom: 0; box-sizing: border-box; padding: 24px 20px 20px; border-radius: 30px 30px 0 0; background: linear-gradient(160deg, #e3f3ec, #fbf0e5); display: flex; flex-direction: column; gap: 12px"><h2 style="margin: 0; font-size: 22px; line-height: 1.3; font-weight: 700; text-align: center">¿Recordarle ahora?</h2><div style="{CARD}; background: #ffffff; padding: 14px 4px; text-align: center; font-size: 16px; line-height: 1.45; text-wrap: balance"><strong style="display: block; font-size: 18px; font-weight: 600">{motivo}</strong>Es un horario restringido para cobrar.</div><p style="margin: 0; padding: 0 4px 4px; font-size: 15px; line-height: 1.45; text-align: center; text-wrap: balance; color: {MUT}">Mejor recuérdale de lunes a viernes, de 7 de la mañana a 8 de la noche, si no es feriado.</p>{ahora}{btn("Mejor después","CuentaRecordar.dc.html",False)}</section>'
    screen(clave,'Cuenta',cab_c("Sra. Carmen")+normal,gap=14,over=barra("Fiados")+hoja,tam=tam)
recordarle('RecordarFeriado',"Hoy es feriado.")
recordarle('RecordarNocheChico',"Ya pasaron las 8 de la noche.",CHICO)
