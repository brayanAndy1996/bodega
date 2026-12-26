"""Spec 014: ventas por revisar y lo que entrega un celular cerrado. Por revisar por el usuario. Vistas el 23 de diciembre."""
from kit import *
from aprobadas import field, hint
from spec_002 import link, pin
from spec_003 import SUAVE, aviso, circulo
from spec_006 import nota, saludo, suelto, sueltos, ver
from spec_007 import apagado, corto, faltan, lineas, no_entro, par, roja_que_abre, venta as por_enviar, volver
from spec_009 import cabeza as cabeza_ventas, de_hoy, dia, suma
from spec_010 import barra, ultima
from spec_013 import pregunta, tres, cabeza as cabeza_celulares

AMB,AMB_SUAVE='#7a4a06','#fdebcf'
# Una hora no se parte: «6:40 p. m.» va entera
def entera(t): return re.sub(r'(\d+:\d\d) ([ap])\. m\.',r'\1&nbsp;\2.&nbsp;m.',t).replace('S/ ','S/&nbsp;')

# 34 Ventas por revisar. Las nuevas llevan el punto en ámbar y las revisadas en gris
def motivo(texto,nueva):
    punto=f'<span aria-hidden="true" style="width: 9px; height: 9px; flex: none; margin-top: 7px; border-radius: 50%; background: {"#c77700" if nueva else "#8fa59b"}"></span>'
    return f'<p style="margin: 0; display: flex; gap: 10px; font-size: 15px; line-height: 1.45; color: {INK if nueva else MUT}">{punto}<span style="flex: 1; min-width: 0">{entera(texto)}</span></p>'
def marcada(que,cuando,monto,*motivos,nueva=True,anulada=False,junto=False):
    lado=12 if junto else 16
    c=MUT if anulada else INK
    derecha=f'<span style="text-align: right"><span style="display: block; font-size: 16px; font-weight: 600; color: {MUT}; text-decoration: line-through">{monto}</span><span style="font-size: 14px; color: {MUT}">Anulada</span></span>' if anulada else f'<strong style="font-size: 16px; font-weight: 600; white-space: nowrap">{monto}</strong>'
    arriba=f'<span style="display: flex; align-items: center; gap: {6 if junto else 10}px"><span style="flex: 1; min-width: 0"><strong style="display: block; font-size: 15px; line-height: 1.4; font-weight: 600">{que}</strong><span style="display: block; font-size: 14px; line-height: 1.4; color: {MUT}">{entera(cuando)}</span></span>{derecha}{ic("next",18,MUT)}</span>'
    return f'<a href="Venta.dc.html" aria-label="Venta por revisar, {monto}, {cuando.split(" · ")[0]}" style="{CARD}; padding: 12px {lado-4}px 14px {lado}px; display: flex; flex-direction: column; gap: 10px; color: {c}; text-decoration: none">{arriba}<span style="margin-right: 4px; padding-top: 10px; border-top: 1px solid rgba(21,51,43,0.1); display: flex; flex-direction: column; gap: 8px">{"".join(motivo(m,nueva) for m in motivos)}</span></a>'
# Lo fijo de abajo va sobre blanco, como la barra: la lista se desliza por debajo
def fijo(boton,arriba='',alto=20): return f'<div style="position: absolute; left: 0; right: 0; bottom: 0; box-sizing: border-box; padding: 14px 20px {alto}px; border-radius: 28px 28px 0 0; background: #fffdfb; box-shadow: 0 -8px 24px rgba(31,84,68,0.09); display: flex; flex-direction: column; gap: 12px">{arriba}{boton}</div>'
def revise(t): return btn(t,"Marcadas.dc.html",False)
CIERRE="Se hizo después de cerrarse la sesión de ese celular, que fue ayer, 6:00 p. m."
cab=top("Ventas por revisar","InicioH.dc.html")
def lista(junto=False): return h2("Nuevas")+marcada("Leche Gloria 400 g y 3 más","ayer, 6:40 p. m. · Yape / Plin","S/ 17.00",CIERRE+" Si no la conoces, anúlala.",junto=junto)+marcada("Leche Gloria 400 g","hoy, 9:00 a. m. · Efectivo","S/ 9.00","Se hizo antes de que contaras y llegó después: restó 2 de Leche Gloria 400 g. Si al contar ya no estaban, corrige el stock.",junto=junto)+marcada("Pan francés","hoy, 10:42 a. m. · Efectivo","S/ 1.50","La hora de ese celular estaba mal: decía 20 de diciembre de 2028, 10:42 a. m. La app puso hoy, 10:42 a. m.",junto=junto)+h2("Ya las revisaste")+marcada("Papa amarilla","ayer, 10:40 a. m. · Efectivo","S/ 2.30","Se cobró Papa amarilla a S/ 3.50 el kilo y en tu lista estaba a S/ 4.00.",nueva=False,junto=junto)
screen('Marcadas','Ventas por revisar',cab+lista(),gap=12,over=fijo(revise("Ya revisé las 3")))
screen('MarcadasChico','Ventas por revisar',cab+lista(True),gap=12,over=fijo(revise("Ya revisé las 3"),alto=14),tam=CHICO)
screen('MarcadasSinInternet','Ventas por revisar',cab+lista(),gap=12,over=fijo(apagado(revise("Ya revisé las 3")),nota("Sin internet. Puede haber más ventas por revisar. Para marcarlas necesitas internet.","offline")))
# 2 leches a 4.00, 3 gaseosas a 2.50, 0.571 kg de papa a 3.50 y 1 arroz a 5.50: S/ 23.00
screen('MarcadasVarios','Ventas por revisar',cab+h2("Nuevas")+marcada("Leche Gloria 400 g y 3 más","hoy, 9:00 a. m. · Yape / Plin","S/ 23.00",
    "Se cobró Leche Gloria 400 g a S/ 4.00 y en tu lista estaba a S/ 4.50. Se cobró Gaseosa 500 ml a S/ 2.50 y en tu lista estaba a S/ 3.00. Se cobró Papa amarilla a S/ 3.50 el kilo y en tu lista estaba a S/ 4.00. Y 1 producto más.",
    "Se hizo antes de que contaras y llegó después: restó 2 de Leche Gloria 400 g, 3 de Gaseosa 500 ml, 0.571 kg de Papa amarilla y 1 producto más. Si al contar ya no estaban, corrige el stock.")
    +h2("Ya las revisaste")+marcada("Queso fresco","ayer, 6:40 p. m. · Efectivo","S/ 5.00",CIERRE,nueva=False,anulada=True),gap=10,over=fijo(revise("Ya la revisé")))
visto=f'<div style="width: 112px; height: 112px; border-radius: 50%; background: rgba(255,255,255,0.6); display: flex; align-items: center; justify-content: center"><div style="width: 80px; height: 80px; border-radius: 50%; background: {GB}; display: flex; align-items: center; justify-content: center">{ic("check",42,"#ffffff",2.8)}</div></div>'
screen('MarcadasVacia','Ventas por revisar',cab+f'<div role="status" style="padding: 70px 10px 0; display: flex; flex-direction: column; align-items: center; gap: 18px; text-align: center">{visto}<p style="margin: 0; font-size: 20px; line-height: 1.4; font-weight: 600">No hay ventas por revisar.</p><p style="margin: -8px 0 0; font-size: 16px; line-height: 1.5; color: {MUT}; text-wrap: balance">Si una llega tarde o con algo raro, la verás aquí.</p></div>',gap=12)

# 02h Inicio · 25b Ventas
por_revisar=f'<a href="Marcadas.dc.html" style="padding: 12px 14px 12px 16px; border-radius: 16px; background: {AMB_SUAVE}; color: {AMB}; box-sizing: border-box; text-decoration: none; display: flex; align-items: center; gap: 12px; font-size: 15px; line-height: 1.45; font-weight: 500">{ic("eye",24,AMB)}<span style="flex: 1">3 ventas por revisar.<br>Toca para verlas.</span>{ic("next",20,AMB)}</a>'
screen('InicioH','Inicio',f'''{saludo}{por_revisar}{search("Buscar por nombre o código")}{ultima}
{h2("Sin código de barras",f'<span style="font-size: 14px; color: {MUT}">Toca para agregar</span>')}
<div style="display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 16px 8px">{"".join(suelto(*p) for p in sueltos)}</div>''',gap=14,over=foot(ver,74)+barra("Inicio"))
def entrada(debajo,nuevas):
    fondo,c,d=(f'background: {AMB_SUAVE}; border-radius: 20px; box-sizing: border-box',AMB,AMB) if nuevas else (CARD,INK,MUT)
    return f'<a href="Marcadas.dc.html" style="{fondo}; padding: 12px 12px 12px 16px; min-height: 66px; display: flex; align-items: center; gap: 12px; color: {c}; text-decoration: none">{ic("eye",24,d)}<span style="flex: 1; min-width: 0"><strong style="display: block; font-size: 15px; line-height: 1.4; font-weight: 600">Ventas por revisar</strong><span style="font-size: 14px; color: {d}">{debajo}</span></span>{ic("next",18,d)}</a>'
def ventas(clave,debajo,nuevas): screen(clave,'Ventas',cabeza_ventas+dia("Hoy")+suma("S/ 27.10","3 ventas","1 anulada de S/ 2.30, no suma")+entrada(debajo,nuevas)+de_hoy,gap=12)
ventas('VentasB',"3 nuevas",True)
ventas('VentasRevisadas',"Ya las revisaste",False)

# 20c Ingreso: la tarjeta reemplaza al dibujo y al saludo
def entrega(t): return f'<div role="status" style="{SUAVE}; border-radius: 20px; padding: 14px 16px; display: flex; align-items: center; gap: 14px">{circulo("save",44)}<span style="flex: 1; font-size: 15px; line-height: 1.45">{t}</span></div>'
otro_celular=aviso("Entraron con tu cuenta desde otro celular. Tu plan permite usar uno a la vez.")
def olvido(abierto): return f'<details style="{CARD}; padding: {"4px" if abierto else "2px"} 16px"{" open" if abierto else ""}><summary style="min-height: {44 if abierto else 48}px; display: flex; align-items: center; gap: 8px; font-size: 16px; font-weight: 600; color: {GRN}; cursor: pointer">¿Olvidaste tu PIN?</summary><p style="margin: 0; padding: 0 0 14px; font-size: 14px; line-height: 1.5; color: {MUT}">Escríbenos por WhatsApp desde tu número registrado y te enviaremos un PIN nuevo.</p></details>'
internet=f'<p style="margin: 0; font-size: 14px; line-height: 1.45; text-align: center; color: {MUT}">Para entrar necesitas internet.</p>'
entrar=btn("Ingresar","InicioB.dc.html")
crear=link("Crear mi bodega","Registro.dc.html","margin: -4px 0 -10px")
def ingreso(clave,arriba,tam=(W,H)):
    chico=tam==CHICO
    campos=top("Ingresar","MainB.dc.html")+arriba+field("Tu celular","",pre="+51")+pin(-1,"Tu PIN","")
    # En el celular chico el botón va antes de «¿Olvidaste tu PIN?»; «Crear mi bodega» sigue abajo, al deslizar
    if chico: screen(clave,'Ingresar',campos+internet+entrar+olvido(False),gap=9,tam=tam)
    else: screen(clave,'Ingresar',campos+olvido(True),gap=15,over=foot(internet+entrar+crear))
FALTAN="Faltan enviar 6 ventas. Se enviarán {} No borres la app."
sin_conexion=otro_celular+entrega(FALTAN.format("solas cuando haya internet."))
ingreso('IngresoEnviando',entrega("Enviando 6 ventas… Deja la app abierta."))
ingreso('IngresoFaltan',sin_conexion)
ingreso('IngresoFaltanChico',sin_conexion,CHICO)
ingreso('IngresoAlEntrar',entrega(FALTAN.format("cuando vuelvas a entrar.")))
ingreso('IngresoListo',entrega("Listo. Se enviaron las 6 ventas que faltaban."))
una_no_entro=roja_que_abre("1 venta de S/&nbsp;12.00 no entró a tus cuentas. Toca para verla.")
ingreso('IngresoNoEntro',una_no_entro)

# 01c Bienvenida: las mismas tarjetas en el lugar de la canasta. Todo en una columna; lo de «Vende aunque…» baja hasta el final si sobra sitio
def bienvenida(clave,*tarjetas,tam=(W,H)):
    screen(clave,'Bienvenida',f'''<div style="min-height: {tam[1]-46}px; display: flex; flex-direction: column; gap: 12px"><div style="width: 56px; height: 56px; flex: none; border-radius: 50%; background: rgba(255,255,255,0.75); display: flex; align-items: center; justify-content: center">{ic("scan",27,GRN,2)}</div>
<h1 style="margin: 14px 0 0; font-size: 39px; line-height: 1.14; font-weight: 700; letter-spacing: -0.5px"><span style="color: {GRN}">Tu bodega,</span><br>en tu celular</h1>
<p style="margin: 0; max-width: 300px; font-size: 17px; line-height: 1.5; color: {MUT}">Escanea, vende y lleva la cuenta de tu stock y tus fiados.</p>
<div style="display: flex; align-items: center; gap: 14px; margin-top: 4px">{btn("Empezar","Registro.dc.html",st=f"min-width: {160 if tam==CHICO else 178}px")}{link("Ya tengo cuenta","Ingreso.dc.html","white-space: nowrap")}</div>
<div style="margin-top: 4px; display: flex; flex-direction: column; gap: 12px">{"".join(tarjetas)}</div>
<div style="{CARD}; margin-top: auto; border-radius: 26px; min-height: 56px; padding: 10px 12px; display: flex; align-items: center; justify-content: center; gap: 10px; font-size: 15px; font-weight: 500">{ic("check",21,GRN,2.4)}<span>Vende aunque se vaya el internet</span></div></div>''',tam=tam)
bienvenida('BienvenidaFaltan',entrega(FALTAN.format("solas cuando haya internet.")))
bienvenida('BienvenidaNoEntroChico',entrega(FALTAN.format("cuando vuelvas a entrar.")),una_no_entro,tam=CHICO)

# 24c Ventas por enviar: la que ya estaba en las cuentas, en gris
MIRALA='Vale la de «Ventas»: mírala antes de anotar nada.'
def ya_estaba(*botones,que=MIRALA): return f'''<section style="border-radius: 24px; background: rgba(21,51,43,0.08); padding: 16px; display: flex; flex-direction: column; gap: 12px"><p role="status" style="margin: 0; padding: 0 2px; font-size: 15px; line-height: 1.45">Esta venta ya estaba en tus cuentas, con otros datos. {que}</p>
<div style="border-radius: 18px; background: rgba(255,255,255,0.88); padding: 14px 16px; display: flex; flex-direction: column; gap: 10px"><div><strong style="display: block; font-size: 16px; line-height: 1.35; font-weight: 600">S/ 4.50 · Efectivo</strong><span style="font-size: 14px; color: {MUT}">ayer, 5:20 p. m. · 1 producto</span></div>{lineas(("1 × Leche Gloria 400 g","S/ 4.50"))}{par(*botones) if len(botones)>1 else botones[0]}</div></section>'''
screen('PorEnviarYaEstaba','Ventas por enviar',volver+ya_estaba(corto("Ver la que vale"),corto("Ya la vi"))+faltan("Faltan enviar 3 ventas","S/ 45.50")+por_enviar("hoy, 10:42 a. m. · 3 productos","S/ 17.00 · Yape / Plin"),gap=14)
tarde=no_entro.replace("No encontramos ese producto en tu bodega.","Esta venta se hizo más de 3 días después de cerrarse la sesión de este celular.").replace(par(corto("Probar otra vez"),corto("Ya la anoté")),corto("Ya la anoté"))
assert "Probar otra vez" not in tarde
screen('PorEnviarSinSesion','Ventas por enviar',top("Ventas por enviar","IngresoNoEntro.dc.html")+tarde+ya_estaba(corto("Ya la vi"),que='No la anotes otra vez.'),gap=14)

# 32b Celulares con tu cuenta: la frase nueva de la pregunta
nueva=pregunta.replace("se enviarán cuando vuelva a entrar.","se enviarán solas cuando tenga internet.")
assert nueva!=pregunta and tarde!=no_entro
screen('CelularesPreguntaB','Celulares con tu cuenta',cabeza_celulares+tres,gap=14,over=nueva)
