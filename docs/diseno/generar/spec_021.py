"""Spec 021: el PIN olvidado, en la app y en el panel. Por revisar por el usuario. Textos: «En la app» y «En el panel» de `valores.md`. Todo es inventado: los celulares 900 000 00x y el código 1234 5678 9012."""
from kit import *
from aprobadas import field, hint
from spec_002 import link, pin
from spec_003 import aviso
from spec_006 import nota
from spec_007 import apagado
from spec_015 import buscar, hoy_vendiste, sin_codigo
from spec_017 import barra, pila, saludo
from spec_018 import cabeza, grande
from spec_019 import mas, sueltos
from spec_020 import LARGO, clara, estado, mal, pagina, titulo, volver

# Una casilla para marcar: toda la fila se toca
def marca(t,si,debajo=''):
    cuadro=f'<span aria-hidden="true" style="width: 28px; height: 28px; flex: none; box-sizing: border-box; border-radius: 9px; {"background: "+GRN if si else "background: #ffffff; border: 2px solid #8fa59b"}; display: flex; align-items: center; justify-content: center">{ic("check",18,"#ffffff",3.2) if si else ""}</span>'
    return f'<div role="checkbox" aria-checked="{"true" if si else "false"}" style="{CARD}; min-height: 52px; padding: 11px 14px; {f"border: 2px solid {GRN}; padding: 10px 13px; background: #ffffff; " if si else ""}display: flex; align-items: {"flex-start" if debajo else "center"}; gap: 12px"><span style="flex: none">{cuadro}</span><span style="flex: 1; min-width: 0"><strong style="display: block; font-size: 15px; line-height: 28px; font-weight: 600">{t}</strong>{f"""<span style="display: block; font-size: 14px; line-height: 1.45; color: {MUT}">{debajo}</span>""" if debajo else ""}</span></div>'.replace('line-height: 28px','line-height: 1.4; padding-top: 3px' if debajo else 'line-height: 1.4')

# 43 Olvidé mi PIN · Mi número ya tiene cuenta
def pasos(*p): return f'<ol style="{CARD}; margin: 0; padding: 16px; list-style: none; display: flex; flex-direction: column; gap: 10px; font-size: 16px; line-height: 1.45">'+''.join(f'<li style="display: flex; gap: 8px"><strong style="width: 20px; flex: none; font-weight: 700; color: {GRN}">{i}.</strong><span>{t}</span></li>' for i,t in enumerate(p,1))+'</ol>'
CODIGO_,CREAS="Ahí te enviaremos un código de 12 números.","Con ese código creas tu PIN nuevo."
CON=pasos("Escríbenos por WhatsApp desde el celular con el que te registraste.",CODIGO_,CREAS)
SIN=pasos("Escríbele por WhatsApp a quien te alquila la app, desde el celular con el que te registraste.",CODIGO_,CREAS)
abajo=f'<div style="padding: 0 4px; display: flex; flex-direction: column; gap: 8px">{hint("¿Perdiste el chip? Pide a tu operador el mismo número. Por seguridad, solo enviamos el código a ese número.")}{hint("Tus ventas por enviar no se pierden. No borres la app.")}</div>'
escribir=btn("Escribir por WhatsApp","#",False,icon="chat")
tengo="Ya tengo mi código"
dibujo_=lambda n: f'<div aria-hidden="true" style="display: flex; justify-content: center">{im(n,120,"filter: drop-shadow(0 12px 12px rgba(60,50,30,0.18))")}</div>'
screen('Olvide','Olvidé mi PIN',cabeza("Olvidé mi PIN","Ingreso.dc.html")+dibujo_("celular")+CON+pila(escribir,ghost(tengo,"CrearPin.dc.html"),gap=10)+abajo,gap=18)
screen('OlvideChico','Olvidé mi PIN',cabeza("Olvidé mi PIN","Ingreso.dc.html")+CON+pila(escribir,ghost(tengo,"CrearPin.dc.html"),gap=10)+abajo,gap=14,tam=CHICO)
screen('OlvideSinContacto','Olvidé mi PIN',cabeza("Olvidé mi PIN","Ingreso.dc.html")+dibujo_("celular")+SIN+btn(tengo,"CrearPin.dc.html")+abajo,gap=18)
dos=f'<div style="{CARD}; padding: 18px; display: flex; flex-direction: column; gap: 12px; font-size: 16px; line-height: 1.5"><p style="margin: 0">Si la cuenta es tuya, entra con tu PIN.</p><p style="margin: 0">Si otra persona usó tu número, escríbenos por WhatsApp desde ese celular. Lo revisamos y te avisamos cuando quede libre.</p></div>'
screen('NumeroConCuenta','Mi número ya tiene cuenta',grande(top("Mi número ya tiene cuenta","RegistroYaHay.dc.html",'<span style="width: 6px"></span>').replace("font-size: 20px","font-size: 19px"))+dibujo_("tienda")+dos+pila(escribir,ghost("Ya tengo cuenta","Ingreso.dc.html"),gap=10),gap=18)

# 44 Crear mi PIN nuevo
NO_USES=hint("No uses 123456, tu número ni números repetidos.")
aparte=nota("Se cerrará tu cuenta en tus otros celulares. Nunca te llamaremos para pedirte este código.").replace('font-size: 15px','font-size: 14px')
def crear(clave,cel='',cod='',n=-1,falla='',gap=14,**k):
    codigo_=field("El código que te enviamos",cod).replace('type="text"','type="text" inputmode="numeric" autocomplete="one-time-code"')
    screen(clave,'Crear mi PIN nuevo',cabeza("Crear mi PIN nuevo","Olvide.dc.html")+field("Tu celular",cel,pre="+51")+pila(codigo_,hint("Puedes pegar el mensaje entero."),gap=5)+pin(n,"Tu PIN nuevo",NO_USES)+pin(n,"Repite tu PIN nuevo","")+aparte+falla+btn("Crear mi PIN","InicioPinNuevo.dc.html"),gap=gap,**k)
LLENO=dict(cel="900 000 001",cod="1234 5678 9012",n=6)
errado=f'<div role="alert" style="padding: 12px 16px; border-radius: 16px; background: #fbe0d6; color: #94280f; font-size: 15px; line-height: 1.45">Ese código no sirve: está mal escrito, venció o ya se usó. Si ya creaste tu PIN nuevo, entra con él.<a href="Olvide.dc.html" style="margin-top: 10px; min-height: 48px; border-radius: 24px; background: #ffffff; color: #94280f; font-size: 16px; font-weight: 600; text-decoration: none; display: flex; align-items: center; justify-content: center">Pedir otro código</a></div>'
crear('CrearPin')
crear('CrearPinChico',gap=12,tam=CHICO)
crear('CrearPinErrado',**LLENO,falla=errado,gap=10)
crear('CrearPinDuda',**LLENO,falla=mal("No hay conexión con el servidor. Prueba de nuevo. Si dice que el código no sirve, tu PIN ya cambió: entra con el nuevo."),gap=12)

# 20d Ingreso: como en 20c, lo que pasó va en el lugar del dibujo y del saludo
olvidaste=f'<a href="Olvide.dc.html" style="min-height: 48px; color: {GRN}; font-size: 16px; font-weight: 600; text-decoration: none; display: flex; align-items: center; justify-content: center">¿Olvidaste tu PIN?</a>'
def ingreso(clave,por,si=False,tam=(W,H)):
    chico=tam==CHICO
    opcion=marca("Cerrar mi cuenta en los otros celulares",si,"Márcalo si perdiste un celular o te sacan apenas entras. Los demás tendrán que entrar otra vez con su PIN.")
    campos=cabeza("Ingresar","MainB.dc.html")+mal(por)+field("Tu celular","900 000 001" if si else "",pre="+51")+pin(6 if si else -1,"Tu PIN","")+opcion
    boton=btn("Ingresar","InicioCerramos.dc.html" if si else "InicioJ.dc.html")
    nueva=link("Crear mi bodega","Registro.dc.html","margin: -8px 0 -10px")
    if chico: screen(clave,'Ingresar',campos+boton+olvidaste+nueva,gap=8,tam=tam)
    else: screen(clave,'Ingresar',campos+olvidaste,gap=16,over=foot(boton+nueva))
CERRO="El dueño cerró la sesión de este celular."
ingreso('IngresoCerrar',CERRO)
ingreso('IngresoCerrarSi',CERRO,True)
ingreso('IngresoCerrarChico',"Se creó un PIN nuevo para tu cuenta con un código del administrador. Si no fuiste tú, escríbele.",tam=CHICO)

# 02l Inicio, una vez al entrar
def inicio(clave,aviso_): screen(clave,'Inicio',saludo(4)+aviso_+buscar+hoy_vendiste()+sin_codigo+sueltos+mas,gap=12,over=barra("Inicio"))
inicio('InicioPinNuevo',nota("Listo. Ya vale tu PIN nuevo. El administrador lo restableció hoy, 10:40&nbsp;a.&nbsp;m.","check"))
cerramos=nota("Cerramos 2 celulares. ¿Perdiste uno? Cambia también tu PIN.","phone")
inicio('InicioCerramos',cerramos.replace('display: flex; align-items: center; gap: 12px','display: flex; flex-wrap: wrap; align-items: center; gap: 10px 12px').replace('<span>','<span style="flex: 1">')[:-len('</div>')]+ghost("Cambiar mi PIN","CambiarPinC.dc.html","lock","flex: 1 0 100%; min-height: 48px; padding: 4px 16px; border-radius: 24px; background: #ffffff")+'</div>')

# 19b Registro: el celular ya tiene cuenta
gratis=f'<div style="padding: 12px 16px; border-radius: 20px; background: linear-gradient(115deg, #cdeadf, #fbe3d2); border: 1px solid #ffffff; display: flex; align-items: center; gap: 14px">{im("tienda",44)}<div><strong style="display: block; font-size: 16px; font-weight: 600">15 días gratis</strong><span style="font-size: 14px; color: {INK}">Sin tarjeta. Pruebas todo.</span></div></div>'
screen('RegistroYaHay','Crea tu bodega',f'{cabeza("Crea tu bodega","MainB.dc.html")}{gratis}{field("Nombre de tu bodega","Bodega Rosita")}{pila(field("Tu celular","900 000 001",pre="+51"),hint("Con este número entrarás a la app."))}{pin(6,"Crea un PIN de 6 números","")}{pin(6,"Repite el PIN",NO_USES)}{pila(aviso("Ese celular ya tiene una cuenta. Toca «Ya tengo cuenta».").replace("font-weight: 500","line-height: 1.45; font-weight: 500"),link("Yo no creé esa cuenta","NumeroConCuenta.dc.html"),gap=0)}',gap=11,over=foot(btn("Crear mi bodega","InicioJ.dc.html")+link("Ya tengo cuenta","Ingreso.dc.html","margin: -4px 0 -10px")))

# 22c Cambiar mi PIN
otros=f'<div style="{CARD}; padding: 14px 16px; display: flex; align-items: center; gap: 14px">{pic("celular",48,34)}<p style="margin: 0; font-size: 15px; line-height: 1.45">Tus otros celulares tendrán que entrar con el PIN nuevo.</p></div>'
screen('CambiarPinC','Cambiar mi PIN',cabeza("Cambiar mi PIN","AjustesF.dc.html")+pila(pin(0,"Tu PIN de ahora",""),olvidaste.replace('justify-content: center','align-self: flex-start'),gap=2)+pin(-1,"Tu PIN nuevo",NO_USES)+pin(-1,"Repite tu PIN nuevo","")+otros,gap=16,over=foot(btn("Cambiar mi PIN","AjustesF.dc.html")))

# 41b Bodega. Dos botones más, solo sin pagos el segundo
def ficha(nombre,celular,e,frase,registrada): return f'<section style="{CARD}; padding: 16px 18px; display: flex; flex-direction: column; gap: 6px"><h1 style="margin: 0; font-size: 22px; line-height: 1.3; font-weight: 700">{nombre}</h1>{celular}{estado(e,frase)}<span style="font-size: 14px; color: {MUT}">Registrada el {registrada}</span></section>'
con=lambda c: f'<span style="font-size: 15px; color: {MUT}">{c} · Negocio</span>'
sin_=f'<strong style="font-size: 15px; line-height: 1.45; font-weight: 600">Sin celular: su número se liberó.</strong><span style="font-size: 15px; color: {MUT}">Negocio</span>'
mitad='min-width: 0; padding: 4px 8px; white-space: nowrap'
botones=btn("Activar o ampliar","PanelActivar.dc.html")+f'<div style="display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px">{clara("Olvidó su PIN","PanelOlvido.dc.html",st=mitad)}{clara("Liberar número","PanelLiberar.dc.html",st=mitad).replace("color: "+GRN,"color: "+RED)}</div>'
pagos=h2("Pagos anotados")+f'<p style="margin: 0; font-size: 16px; color: {MUT}">Todavía no hay pagos.</p>'
ROSITA=("Bodega Rosita",con("900 000 001"),"En prueba","Prueba hasta el 06/01/2027","22/12/2026")
def una(clave,datos,acciones=botones,encima='',**k): pagina(clave,datos[0],volver+encima+ficha(*datos)+acciones+pagos,**k)
una('PanelBodegaB',ROSITA)
una('PanelBodegaBChico',(LARGO,con("900 000 003"),"En gracia","Venció el 27/12/2026","12/12/2026"),tam=CHICO)
una('PanelBodegaLibre',(ROSITA[0],sin_)+ROSITA[2:],'',nota("Listo. 900&nbsp;000&nbsp;001 ya puede crear su bodega.","check"))

# 45 Olvidó su PIN. «Crear código» queda siempre a la vista: en una pantalla baja se pega abajo
quien=lambda nombre,c,r: f'<div style="display: flex; flex-direction: column; gap: 2px">{titulo("Olvidó su PIN")}<strong style="font-size: 16px; line-height: 1.4; font-weight: 600">{nombre}</strong><span style="font-size: 14px; color: {MUT}">{c} · Registrada el {r}</span></div>'
punto_=lambda t: f'<li style="display: flex; gap: 10px"><span aria-hidden="true" style="width: 7px; height: 7px; flex: none; margin-top: 8px; border-radius: 50%; background: {GRN}"></span><span>{t}</span></li>'
def comprobar(c): return f'<section style="{CARD}; padding: 14px 16px; display: flex; flex-direction: column; gap: 10px; font-size: 15px; line-height: 1.45"><strong style="font-weight: 600">Antes de crear el código, comprueba que es el dueño:</strong><ul style="margin: 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 8px">{punto_(f"Te escribió por WhatsApp desde {c}. Si fue desde otro número, no sigas.")}{punto_("Te dijo el nombre de su bodega y más o menos cuándo la registró.")}</ul></section>'
junto=lambda t: t.replace('900 000 00','900&nbsp;000&nbsp;00')
sigue=hint("Su PIN y sus celulares siguen igual hasta que use el código. Si le creas otro, el anterior deja de servir.",INK)
ajena=hint("¿Dice que no creó esta bodega? No le des un código: vería datos de otra persona. Usa «Liberar número».")
crear_codigo=apagado(btn("Crear código","PanelCodigo.dc.html")); cancelar=clara("Cancelar","PanelBodegaB.dc.html")
cuerpo=lambda n,c,r: quien(n,c,r)+junto(comprobar(c))+marca("Ya comprobé las dos cosas",False)+f'<div style="padding: 0 4px; display: flex; flex-direction: column; gap: 10px">{sigue}{ajena}</div>'
pagina('PanelOlvido','Olvidó su PIN',cuerpo("Bodega Rosita","900 000 001","22/12/2026")+pila(crear_codigo,cancelar,gap=8))
fija=lambda t: f'<div style="position: absolute; left: 0; right: 0; bottom: 0; box-sizing: border-box; padding: 10px 20px 12px; background: #fffdfb; box-shadow: 0 -8px 24px rgba(31,84,68,0.09); display: grid; grid-template-columns: auto minmax(0, 1fr); align-items: center; gap: 10px">{t}</div>'
pagina('PanelOlvidoChico','Olvidó su PIN',cuerpo(LARGO,"900 000 003","12/12/2026"),tam=CHICO,gap=12,over=fija(clara("Cancelar","PanelBodegaBChico.dc.html",st="background: #d6eee4; border-color: #d6eee4")+crear_codigo))
MENSAJE=f'''Hola. Este es tu código para crear un PIN nuevo en Mi Bodega:
1234&nbsp;5678&nbsp;9012
Vence el 29/12/2026, 10:40 y sirve una vez.
En la app toca «¿Olvidaste tu PIN?» y luego «Ya tengo mi código».
No se lo des a nadie. Si no lo pediste, no hagas nada: tu PIN sigue igual.'''
def creado(clave,**k):
    chico=k.get('tam')==CHICO
    codigo_=f'<section role="status" style="padding: {10 if chico else 16}px 16px; border-radius: 22px; background: linear-gradient(115deg, #cdeadf 0%, #e6f2ea 55%, #fbe3d2 100%); border: 1px solid #ffffff; display: flex; flex-direction: column; align-items: center; text-align: center"><span style="font-size: 15px">Código para 900&nbsp;000&nbsp;001</span><strong style="font-size: 32px; line-height: 1.3; font-weight: 700; white-space: nowrap">1234 5678 9012</strong><span style="font-size: 14px; color: {MUT}">Vence el 29/12/2026, 10:40. Sirve una vez.</span></section>'
    recuadro=f'<div style="padding: {10 if chico else 14}px 14px; border-radius: 16px; border: 1.5px solid #b5c8bf; background: #ffffff; font-size: 14px; line-height: 1.45; white-space: pre-line">{MENSAJE}</div>'
    pagina(clave,'Olvidó su PIN',titulo("Olvidó su PIN")+codigo_+recuadro+pila(btn("Copiar mensaje","#",False),clara("Abrir su WhatsApp","https://wa.me/51900000001","chat"),hint("Pega el mensaje en ese chat y en ningún otro. Al salir de aquí no se vuelve a mostrar."),clara("Listo","PanelBodegaB.dc.html"),gap=8 if chico else 10),gap=10 if chico else 14,**k)
creado('PanelCodigo')
creado('PanelCodigoChico',tam=CHICO)
creado('PanelCodigoAncho',tam=ANCHO)

# 46 Liberar: la hoja de 37 y 41. «Sí, liberar» se enciende al marcar
def liberar(clave,datos,c,**k):
    si=f'<button type="button" disabled style="min-height: 56px; border-radius: 28px; border: 1.5px solid {RED}; background: #ffffff; color: {RED}; opacity: 0.5; font: inherit; font-size: 17px; font-weight: 600">Sí, liberar</button>'
    n=c.replace(' ','&nbsp;')
    hoja=f'<div aria-hidden="true" style="position: absolute; inset: 0; background: rgba(14,42,34,0.35)"></div><section role="alertdialog" aria-label="¿Liberar {c}?" style="position: absolute; left: 0; right: 0; bottom: 0; box-sizing: border-box; padding: 24px 20px 20px; border-radius: 30px 30px 0 0; background: linear-gradient(160deg, #e3f3ec, #fbf0e5); display: flex; flex-direction: column; gap: 14px"><h2 style="margin: 0; font-size: 22px; line-height: 1.3; font-weight: 700; text-align: center">¿Liberar {n}?</h2><p style="margin: 0; padding: 0 4px; font-size: 16px; line-height: 1.5">Hazlo solo si te escribieron desde ese número y dicen que no crearon esta bodega. Quien la usa ya no podrá entrar. Sus datos se guardan, pero nadie los verá. No se puede deshacer.</p>{marca("Me escribieron desde "+n,False)}{si}{btn("No","PanelBodegaB.dc.html",False)}</section>'
    una(clave,datos,over=hoja,**k)
liberar('PanelLiberar',ROSITA,"900 000 001")
liberar('PanelLiberarChico',(LARGO,con("900 000 003"),"En gracia","Venció el 27/12/2026","12/12/2026"),"900 000 003",tam=CHICO)
