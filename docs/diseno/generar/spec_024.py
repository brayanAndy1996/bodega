"""Spec 024: quién hizo qué. Por revisar por el usuario. Textos: `valores.md`. Es «El día de María», el 21 de diciembre; la tercera por ver, de Luis, y lo de otros días son inventados."""
from kit import *
from spec_003 import fila, icono
from spec_007 import apagado, bodega, pantalla
from spec_009 import cobraste, vacio
from spec_010 import fiaste
from spec_011 import caja_gris
from spec_012 import anular, arriba as arriba_venta, boton_imprimir, co01, cuando, enviar, filas
from spec_014 import AMB, AMB_SUAVE, entera, fijo, por_revisar, visto
from spec_015 import buscar, sin_codigo
from spec_006 import nota
from spec_017 import barra, saludo
from spec_018 import cabeza, grande
from spec_019 import mas, sueltos
from spec_022 import baja
from spec_023 import de_todos, sale
from spec_028 import guardados

# Ni una hora, ni un monto, ni «400 g», ni «a S/ 0.50», ni «quedaron 40» se parten
junta=lambda t: re.sub(r'\b(a|había|quedaron) (?=S/|\d)',r'\1&nbsp;',re.sub(r'(\d) (g|kg|ml)\b',r'\1&nbsp;\2',entera(t)))

# Un hecho. El monto y la persona van debajo, nunca al lado. Solo lleva «›» lo que se puede abrir.
# `nuevo`: en «De tus vendedores», el punto de 34, en ámbar o en gris; en «Historial» no hay punto
def hecho(titulo,detalle,pie,abre='',nuevo=None):
    punto='' if nuevo is None else f'<span aria-hidden="true" style="width: 9px; height: 9px; flex: none; align-self: flex-start; margin-top: 7px; border-radius: 50%; background: {"#c77700" if nuevo else "#8fa59b"}"></span>'
    c=MUT if nuevo is False else INK
    debajo=f'<span style="display: block; font-size: 15px; line-height: 1.45; overflow-wrap: anywhere">{junta(detalle)}</span>' if detalle else ''
    dentro=f'{punto}<span style="flex: 1; min-width: 0"><strong style="display: block; font-size: 15px; line-height: 1.5; font-weight: 600">{titulo}</strong>{debajo}<span style="display: block; margin-top: 2px; font-size: 14px; line-height: 1.4; color: {MUT}">{junta(pie)}</span></span>{ic("next",18,MUT) if abre else ""}'
    estilo=f'{CARD}; padding: 11px 12px 11px 16px; min-height: 66px; display: flex; align-items: center; gap: 10px; color: {c}'
    return f'<a href="{abre}.dc.html" style="{estilo}; text-decoration: none">{dentro}</a>' if abre else f'<div style="{estilo}">{dentro}</div>'
V,P_='VentaDeMariaAnulada','ProductoG'
ANULO=("Venta anulada","S/ 17.00 en efectivo, 1 hora después de venderla.")
BAJO=("Precio más bajo","Leche Gloria 400 g: de S/ 4.50 a S/ 0.50")
DE_LUIS=("Venta anulada","S/ 8.50 con Yape o Plin, 2 horas después de venderla. La vendió María.")

# 53 Historial. La primera fila es la de 25b
def de_vendedores(debajo,nuevas=True):
    fondo,c,d=(f'background: {AMB_SUAVE}; border-radius: 20px; box-sizing: border-box',AMB,AMB) if nuevas else (CARD,INK,MUT)
    return f'<a href="DeVendedores.dc.html" style="{fondo}; padding: 12px 12px 12px 16px; min-height: 66px; display: flex; align-items: center; gap: 12px; color: {c}; text-decoration: none">{ic("gente",24,d)}<span style="flex: 1; min-width: 0"><strong style="display: block; font-size: 15px; line-height: 1.4; font-weight: 600">De tus vendedores</strong><span style="font-size: 14px; color: {d}">{debajo}</span></span>{ic("next",18,d)}</a>'
cab=cabeza("Historial","AjustesI.dc.html")
hoy=hecho("Llegó mercadería","Gaseosa 500 ml: había 6, quedaron 16.","María · 12:30 p. m.",P_)+hecho("Pago de un fiado","Carmen: S/ 10.00 en efectivo","María · 12:10 p. m.")+hecho("Stock corregido","Pan francés: había 46, quedaron 40. Conté y no coincidía.","Tú · 12:00 p. m.",P_)+hecho("Precio más alto","Leche Gloria 400 g: de S/ 0.50 a S/ 4.50","María · 11:40 a. m.",P_)+hecho(*BAJO,"María · 11:20 a. m.",P_)+hecho(*ANULO,"María · 11:05 a. m.",V)
dia_de_maria=cab+de_vendedores("3 por ver")+h2("Hoy")+hoy+h2("Ayer")+hecho(*DE_LUIS,"Luis · 6:40 p. m.",V)
screen('Historial','Historial',dia_de_maria,gap=11)
screen('HistorialChico','Historial',dia_de_maria,gap=8,tam=CHICO)
# Sin vendedores no está la primera fila
solo=h2("Hoy")+hecho("Precio más bajo","Gaseosa 500 ml: de S/ 3.00 a S/ 2.50","Tú · 10:42 a. m.",P_)+hecho("Cliente nuevo","Carmen","Tú · 9:30 a. m.")+h2("Ayer")+hecho("Stock corregido","Papa amarilla: había 3.000 kg, quedaron 2.773 kg. Se malogró o se venció.","Tú · 8:15 p. m.",P_)+hecho("Producto nuevo","Leche Gloria 400 g, a S/ 4.50","Tú · 5:20 p. m.",P_)+h2("20 de diciembre")+hecho("Entró a la app","","Tú · 7:05 a. m.")
screen('HistorialSolo','Historial',cab+solo,gap=12)
screen('HistorialSinInternet','Historial',cab+vacio("celular","Necesitas internet para ver el historial.",btn("Probar de nuevo","Historial.dc.html",st="align-self: stretch")).replace('line-height: 1.4; font-weight: 600">Nec','line-height: 1.4; font-weight: 600; text-wrap: balance">Nec'),gap=16)

# 54 De tus vendedores: 34, con los hechos de 53
cab_v=cabeza("De tus vendedores","Historial.dc.html")
que_es=f'<p style="margin: -4px 0 0; padding: 0 6px; font-size: 15px; line-height: 1.45; text-align: center; text-wrap: balance; color: {MUT}">Ventas que anularon y precios que bajaron.</p>'
def nuevos(n): return hecho(*BAJO,"María · hoy, 11:20 a. m.",P_,n)+hecho(*ANULO,"María · hoy, 11:05 a. m.",V,n)+hecho(*DE_LUIS,"Luis · ayer, 6:40 p. m.",V,n)
visto_antes=hecho("Precio más bajo","Huevo: de S/ 0.70 a S/ 0.60","María · ayer, 9:10 a. m.",P_,False)
lista=cab_v+que_es+h2("Nuevo")+nuevos(True)+h2("Ya lo viste")+visto_antes
ya=btn("Ya vi los 3","DeVendedoresVisto.dc.html",False)
screen('DeVendedores','De tus vendedores',lista,gap=12,over=fijo(ya))
screen('DeVendedoresChico','De tus vendedores',lista,gap=10,over=fijo(ya,alto=14),tam=CHICO)
screen('DeVendedoresVisto','De tus vendedores',cab_v+que_es+h2("Ya lo viste")+nuevos(False)+visto_antes,gap=12)
screen('DeVendedoresSinInternet','De tus vendedores',lista,gap=12,over=fijo(apagado(ya),nota("Sin internet. Puede haber algo más por ver.","offline")))
# Aquí no va la frase de arriba: la de abajo dice lo mismo
screen('DeVendedoresNada','De tus vendedores',cab_v+f'<div role="status" style="padding: 70px 10px 0; display: flex; flex-direction: column; align-items: center; gap: 18px; text-align: center">{visto}<p style="margin: 0; font-size: 20px; line-height: 1.4; font-weight: 600">Nada por aquí.</p><p style="margin: -8px 0 0; font-size: 16px; line-height: 1.5; color: {MUT}; text-wrap: balance">Si un vendedor anula una venta o baja un precio, lo verás aquí.</p></div>',gap=12)

# 02n Inicio: la nota de 02h. Con ella, «Hoy vendiste» va baja y todo más junto, como en 02m.
# En el celular chico las notas van debajo de la casilla, como en la app: ahí se deslizan con lo demás
def aviso_ambar(t): return f'<a href="DeVendedores.dc.html" style="padding: 12px 14px 12px 16px; border-radius: 16px; background: {AMB_SUAVE}; color: {AMB}; box-sizing: border-box; text-decoration: none; display: flex; align-items: center; gap: 12px; font-size: 15px; line-height: 1.45; font-weight: 500">{ic("gente",24,AMB)}<span style="flex: 1">{junta(t)}</span>{ic("next",20,AMB)}</a>'
def inicio(clave,notas,tam=(W,H)):
    chico=tam==CHICO
    codigo_=sin_codigo.replace('gap: 10px','gap: 4px; white-space: nowrap') if chico else sin_codigo
    screen(clave,'Inicio',saludo(4)+(buscar+notas if chico else notas+buscar)+baja+codigo_+sueltos+mas,gap=8,over=barra("Inicio"),tam=tam)
inicio('InicioBajaron',aviso_ambar("María bajó un precio: Leche Gloria 400 g, de S/ 4.50 a S/ 0.50.<br>Toca para verlo."))
dos_notas=aviso_ambar("Tus vendedores anularon 2 ventas y bajaron 1 precio.<br>Toca para ver.")+por_revisar
inicio('InicioDosNotas',dos_notas)
inicio('InicioDosNotasChico',dos_notas,CHICO)

# 26g Venta: la tarjeta de quién, al final. Nada va al lado del nombre
DESDE="desde Redmi 23053RN02A"
def quien(*partes): return f'<div style="{CARD}; padding: 14px 18px; display: flex; flex-direction: column; gap: 10px">'+''.join(f'<div style="font-size: 15px; line-height: 1.45"><span style="display: block; color: {MUT}">{a}</span><span style="display: block; overflow-wrap: anywhere">{junta(b)}</span></div>' for a,b in partes)+'</div>'
def pagada(tachado=False): return cobraste("S/ 17.00",tachado)+co01+filas(("Pagó en efectivo","S/ 20.00"),("Vuelto","S/ 3.00"))
vendio=("Vendió",f"María, {DESDE}")
cab_venta=grande(arriba_venta); diez=cuando("hoy, 10:05 a. m.")
botones=foot(enviar+boton_imprimir+anular)
screen('VentaDeMaria','Venta',cab_venta+diez+pagada()+quien(vendio),gap=14,over=botones)
# Bajado hasta el final: lo de arriba ya pasó
screen('VentaDeMariaChico','Venta',f'<div style="margin-top: -108px; display: flex; flex-direction: column; gap: 10px">{cab_venta}{diez}{pagada()}{quien(vendio)}</div>',over=botones,tam=CHICO)
screen('VentaDeMariaAnulada','Venta',cab_venta+diez+caja_gris("Anulada hoy, 11:05 a. m.","Había que devolver S/&nbsp;17.00 en efectivo.")+pagada(True)+quien(vendio,("Anuló",f"María, 1 hora después, {DESDE}")),gap=12,over=foot(boton_imprimir))
screen('VentaDeMariaFiada','Venta',cab_venta+diez+fiaste+co01+filas(("Fiado a","Carmen"))+quien(vendio,("La envió","Luis, hoy, 3:10 p. m.")),gap=14,over=botones)

# 18i Ajustes: «Historial» va tras «Vendedores»
filas_=bodega+fila(icono("fecha"),"Mi plan","Negocio, hasta el 6 de febrero",True,"MiPlan.dc.html")+fila(icono("gente"),"Vendedores","2 con acceso",True,"Vendedores.dc.html")+fila(icono("reloj"),"Historial","Mira quién hizo qué",True,"Historial.dc.html")+de_todos+fila(icono("phone"),"Celulares con tu cuenta","Mira cuáles están abiertos",True,"CelularesNombres.dc.html")+sale
screen('AjustesI','Ajustes',cabeza("Ajustes","InicioK.dc.html")+guardados+f'<div style="{CARD}; padding: 6px 12px">{filas_}</div>{pantalla}',gap=18)
