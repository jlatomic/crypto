# CursoCripto_10-11

## Diapositiva 1

**Índice**
**01. Introducción**
- 02. Seguridad criptográfica
- 03. Aleatoriedad criptográfica
- 04. PRFs y PRPs
- 05. Cifrados de Flujo
- 06. Cifrados de bloque
- 07. Funciones resumen (Hash functions)
- 08. Message Authentication Codes
- 09. Cifrado autenticado
- 10. Criptografía Asimétrica
- 11. Firmas Digitales
- 12. Protocolos de comunicación criptográficos
- 13. Criptografía post cuántica
**1**

## Diapositiva 2

**10 Criptografía asimétrica**
**2**

## Diapositiva 3

**Criptografía asimétrica**
**3**
**3**
**3**
**3**
**3**
**3**
**Historia de la criptografía asimétrica**
- Para resolver las limitaciones de la criptografía simétrica se inventó la criptografía asimétrica, también conocida como criptografía de clave pública. En este modelo, cada usuario dispone de dos claves relacionadas matemáticamente: una clave pública, que puede compartir con todo el mundo, y una clave privada, que debe guardar con mucho cuidado. Este sistema permite establecer secretos a través de canales inseguros, verificar firmas digitales y autenticar identidades sin necesidad de compartir previamente una clave secreta.
- Eso sí, la criptografía asimétrica no vino a jubilar a la simétrica. Es más lenta, requiere claves mayores y consume más recursos. Por este motivo, los sistemas actuales combinan ambas técnicas: utilizan criptografía asimétrica para autenticar a las partes y acordar o transportar una clave de sesión, y después emplean criptografía simétrica para cifrar eficientemente toda la comunicación. En definitiva, una se encarga de las presentaciones y la otra hace el trabajo pesado. Juntas forman un equipo bastante difícil de superar.

> 🗒️ **Notas:** 3

## Diapositiva 4

**Criptografía asimétrica**
**4**
**4**
**4**
**4**
**4**
**4**
**Historia de la criptografía asimétrica: Diffie-Hellman**
- El primer gran salto público llegó en 1976, cuando Whitfield Diffie y Martin Hellman publicaron el artículo New Directions in Cryptography. Su propuesta introducía una idea que, para la época, parecía casi magia: dos personas podían acordar una clave secreta a través de un canal completamente público sin enviar directamente esa clave. Era como ponerse de acuerdo sobre una contraseña gritándose números desde extremos opuestos de una plaza, delante de un espía, y conseguir que el espía terminara con muchos apuntes, pero ninguna respuesta útil.
- Este mecanismo, conocido como intercambio de claves Diffie-Hellman, no cifra por sí solo los mensajes. Su función es permitir que dos participantes generen un secreto compartido que después puede utilizarse como clave en un algoritmo simétrico. Su seguridad se apoya en la dificultad de resolver determinados problemas matemáticos, originalmente el problema del logaritmo discreto. En lenguaje menos académico: multiplicar y elevar números es relativamente fácil, pero intentar deshacer ciertas operaciones sin conocer el secreto puede convertirse en una tarde muy larga, incluso para un ordenador con café ilimitado.

> 🗒️ **Notas:** 4

## Diapositiva 5

**Criptografía asimétrica**
**5**
**5**
**5**
**5**
**5**
**5**
**Historia de la criptografía asimétrica: RSA**
- en 1977, llegaron Ron Rivest, Adi Shamir y Leonard Adleman, investigadores del MIT, con el algoritmo RSA, llamado así por las iniciales de sus apellidos. El sistema se difundió inicialmente en 1977 y fue publicado formalmente en 1978. Por suerte para Adleman, nadie decidió ordenar los apellidos alfabéticamente, porque ASR habría sonado bastante peor.
- RSA convirtió la idea de la criptografía de clave pública en una construcción práctica. Permitía publicar una clave para que cualquiera pudiera cifrar un mensaje, mientras que únicamente el propietario de la clave privada podía descifrarlo. También permitía hacer la operación complementaria: utilizar la clave privada para producir una firma que cualquiera pudiera verificar con la clave pública.

> 🗒️ **Notas:** 5

## Diapositiva 6

**Criptografía asimétrica**
**6**
**6**
**6**
**6**
**6**
**6**
**Historia de la criptografía asimétrica**
**Toda esa revolución supuso tres avances fundamentales:**
- Cifrado sin secreto compartido previo: Ya no era necesario reunirse en un aparcamiento oscuro para intercambiar una contraseña escrita en un papel sospechosamente doblado.
- Firmas digitales: Era posible demostrar que un mensaje procedía de una persona concreta y que no había sido modificado por el camino. En otras palabras, el equivalente digital de firmar un contrato.
- Autenticación de identidades: Las claves públicas podían vincularse a personas, servidores u organizaciones mediante certificados digitales. Así, un usuario podía tener cierta confianza en que estaba hablando con su banco y no con un tercero suplantando su identidad.

> 🗒️ **Notas:** 6

## Diapositiva 7

**Criptografía asimétrica**
**7**
**7**
**7**
**7**
**7**
**7**
**Historia de la criptografía asimétrica**
- Con el tiempo aparecieron otros sistemas asimétricos, como la criptografía de curva elíptica, que permite alcanzar niveles de seguridad elevados utilizando claves más pequeñas que las de RSA. Esto reduce el almacenamiento, el ancho de banda y la cantidad de cálculos necesarios. En resumen, consigue una seguridad considerable sin obligar al procesador a solicitar una baja laboral.
- Pero la criptografía asimétrica seguía siendo bastante más lenta que la simétrica. La solución fue construir sistemas híbridos:
- El cliente contacta con el servidor.
- El servidor demuestra su identidad mediante un certificado digital.
- Ambos acuerdan una clave de sesión utilizando criptografía asimétrica.
- A partir de ahí, emplean cifrado simétrico para proteger los datos.
- Este modelo híbrido es una de las bases de protocolos como TLS, utilizado para proteger las comunicaciones mediante HTTPS. La criptografía asimétrica resuelve el problema de la confianza y el establecimiento inicial de claves, mientras que la simétrica proporciona la velocidad necesaria para transmitir grandes cantidades de información.

> 🗒️ **Notas:** 7

## Diapositiva 8

**Criptografía asimétrica**
**8**
**8**
**8**
**8**
**8**
**8**
**Funciones trampa (TDF)**
- Una función trampa, o trapdoor function (TDF) , es una función  que puede calcularse eficientemente en un sentido, pero que resulta computacionalmente difícil de invertir sin conocer cierta información secreta denominada trampa. Cuando se dispone de dicha trampa, la inversión puede realizarse de manera eficiente.
- Sean  e  dos sets finitos, una trapdoor function  se define sobre  como tres algoritmos eficientes  dónde:
- es un algoritmo probabilístico de generación de clave que se invoca como  dónde  es la clave pública, y  la clave secreta o privada.
- es un algoritmo determinista  dónde  es la clave pública generada por , y . La salida
- es un algoritmo determinista  dónde  es la clave secreta generada por , y . La salida
- Adicionalmente siempre se cumple que para todo par  generado por , y para todo :

> 🗒️ **Notas:** 8

## Diapositiva 9

**Criptografía asimétrica**
**9**
**9**
**9**
**9**
**9**
**9**
**Funciones trampa (TDF): Permutación**
- En el caso especial dónde , entonces  no es solo uno a uno, sino que además es sobre sobre el mismo espacio, por lo que  será una permutación sobre el set , en este caso especial llamaremos a  una trapdoor permutation sobre .
- A diferencia de las PRPs dónde la propiedad de seguridad que nos interesaba es la indistinguibilidad de una salida verdaderamente aleatoria, en el caso de las trapdoor Permutations, nos interesa la one wayness (OW) la cual nos dice que dados  e , para un  desconocido, es difícil calcular  sin el conocimiento de .

> 🗒️ **Notas:** 9

## Diapositiva 10

**Criptografía asimétrica**
**10**
**10**
**10**
**10**
**10**
**10**
**Funciones trampa (TDF): Permutación**
**es una trapdoor function segura si para “eff ppt” :**
**es “insignificante”**

> 🗒️ **Notas:** 10

## Diapositiva 11

**Ejercicios**
**11**
**11**
**11**
**11**
**11**
**11**
- Juan y Pedro, acaban de aprender el funcionamiento de una trapdoor function, y han decidido crear su intercambio de claves asimétrico dada una trapdoor permutation segura , el protocolo funciona de la siguiente manera:
**Analiza las propiedades de seguridad de este esquema.**

> 🗒️ **Notas:** 11

## Diapositiva 12

**Criptografía asimétrica**
**12**
**12**
**12**
**12**
**12**
**12**
**RSA**
- Todos los mecanismos basados en RSA, como el cifrado RSA, las firmas RSA, o determinados mecanismos de encapsulación de claves (KEM) parten de una misma operación matemática: la trapdoor permutation de RSA. Esta permutación se basa en aritmética modular, y se construye de la siguiente forma.
- Primero se seleccionan dos números primos grandes (del orden de miles de bits) y distintos,  y , y se calcula:
- El valor  lo denominaremos módulo RSA. También se elige un exponente público  normalmente , el cual debe cumplir unas propiedades aritméticas que facilitarán las operaciones en RSA. La trapdoor permutation de RSA transforma un elemento
- en otro elemento del mismo grupo multiplicativo mediante la operación
- Aquí  representa el conjunto de números enteros entre  y  que son coprimos con . Dicho de una forma más intuitiva, la operación consiste en elevar  a , y quedarse con el resto de la división entre . La clave pública  está formada por:

> 🗒️ **Notas:** 12

## Diapositiva 13

**Criptografía asimétrica**
**13**
**13**
**13**
**13**
**13**
**13**
**RSA**
**Cualquier persona que conozca  puede calcular para cualquier :**
- Para invertir la operación se utiliza un exponente privado  calculado tal que sea el inverso de  módulo  (también llamada función phi de Euler)
- Dónde  es el número de elementos de , es decir, el número de números menor que  y coprimos con . En el caso especial usado en RSA dónde , siempre se cumple que:

> 🗒️ **Notas:** 13

## Diapositiva 14

**Criptografía asimétrica**
**14**
**14**
**14**
**14**
**14**
**14**
**RSA: Trapdoor permutation**
- se calcula a partir de  ,  y  con el algoritmo extendido de Euclides, el cual nos permite calcular el inverso de un número módulo  , por ello conocer  o  , también nos permite conocer la clave privada . Para recuperar el valor original calculamos:
- Por tanto, según el modelo de trapdoor permutation, podemos definir la función pública y su inversa como:

> 🗒️ **Notas:** 14

## Diapositiva 15

**Criptografía asimétrica**
**15**
**15**
**15**
**15**
**15**
**15**
**RSA: Trapdoor permutation**
**Interpretación desde la criptografía aplicada:**
- Dado que este es un curso de criptografía aplicada, no nos vamos a meter en la demostración matemática de porque se considera difícil de calcular  dados . Lo importante es comprender las siguientes propiedades prácticas:
- en RSA es un algoritmo que primero genera dos primos  y  de forma uniformemente aleatoria, y luego calcula N a partir de ellos. Después establece  y  como  , calcula  con el algoritmo extendido de Euclides, y establece  como clave privada.
- Todo el mundo puede calcular  para cualquier , pero solo si tienes  , puede evaluar  para un valor
- La transformación es una permutación sobre su dominio, por lo que:
- RSA opera sobre número enteros, no sobre textos archivos o mensajes, por lo que para procesar cualquier dato con RSA, primero hay que convertirlo en un entero  .

> 🗒️ **Notas:** 15

## Diapositiva 16

**Criptografía asimétrica**
**16**
**16**
**16**
**16**
**16**
**16**
**RSA: seguridad computacional**
**Tamaño Clave**
- RSA-2048
- RSA-3072
- RSA-4096
- Módulo N
- 2048 bits
- 3072 bits
- 4096 bits
- Primo p
- 1024 bits
- 1536 bits
- 2048 bits
- Primo q
- 1024 bits
- 1536 bits
- 2048 bits
- Clave secreta d
- hasta 2048 bits
- Hasta 3072 bits
- Hast 4096 bits
- Seguridad clásica según NIST
- 112 bits
- 128 bits
- 140 bits(aprox)
**Tamaño Clave**
- RSA-2048
- RSA-3072
- RSA-4096
- Módulo N
- 2048 bits
- 3072 bits
- 4096 bits
- Primo p
- Primo q
- Clave secreta d
- hasta 2048 bits
- Hasta 3072 bits
- Hast 4096 bits
- Seguridad clásica según NIST
- Como curiosidad, RSA tienes los siguientes tamaños de clave, los cuales son equivalentes en seguridad a AES tal que:
- (nota, el valor del exponente público  es siempre el mismo = 65537)
- Como podemos observar, tamaños de clave mucho más grandes proporcionan muchos menos bits de seguridad clásica, si quisiéramos los 256 bits de seguridad clásica de AES necesitaríamos un módulo de RSA de 15360 bits, algo rara vez usado en el mundo real. Esto es algo común en la criptografía simétrica, dónde el tamaño de clave no representa el nivel de seguridad clásica en bits a diferencia de la mayoría de los algoritmos simétricos modernos.

> 🗒️ **Notas:** 16

## Diapositiva 17

**Ejercicios**
**17**
**17**
**17**
**17**
**17**
**17**
- ¿Por qué no elegimos  para así tener que realizar menos operaciones al cifrar un número?
- ¿Si simplemente convertimos un mensaje  en un número , y aplicamos , ¿el cifrado resultante será considerado “un cifrado seguro”? ¿Por qué?
- Si usamos un esquema de intercambio de clave seguro basado en RSA-4096, y luego con la clave intercambiada usamos AES256-EAX para cifrar los mensajes, ¿Qué nivel de seguridad clásica en bits tendrá el protocolo?

> 🗒️ **Notas:** 17

## Diapositiva 18

**Criptografía asimétrica**
**18**
**18**
**18**
**18**
**18**
**18**
**Diffie-Hellman**
- El algoritmo Diffie-Hellman es un mecanismo que permite a dos participantes establecer un secreto compartido a través de un canal público. A diferencia de RSA, no es una trapdoor permutation. Utiliza la exponenciación modular en un grupo multiplicativo finito y su seguridad se basa en el problema del logaritmo discreto.

> 🗒️ **Notas:** 18

## Diapositiva 19

**Criptografía asimétrica**
**19**
**19**
**19**
**19**
**19**
**19**
**Diffie-Hellman**
**Funciona de la siguiente manera:**
- Se escogen dos parámetros públicos:
- , un primo grande
- , un generador del subgrupo multiplicativo (nota: un generador es un número  cuyas potencias módulo  producen todos los elementos del grupo , por ejemplo 2 es generador en módulo 11).Estos dos valores son públicos y los puede conocer Alice, Bob, o cualquier adversario sin problema.
- Alice elige de forma uniformemente aleatoria una clave privada , y calcula su clave pública tal que:
- Bob elige de forma uniformemente aleatoria una clave privada , y calcula su clave pública tal que:

> 🗒️ **Notas:** 19

## Diapositiva 20

**Criptografía asimétrica**
**20**
**20**
**20**
**20**
**20**
**20**
**Diffie-Hellman**
**Después, Alice envía  a Bob, y Bob envía  a Alice. Los dos calculan:**
- Alice calcula:
- Bob calcula:
- Ambos obtienen exactamente el mismo valor:

> 🗒️ **Notas:** 20

## Diapositiva 21

**Criptografía asimétrica**
**21**
**21**
**21**
**21**
**21**
**21**
**Diffie-Hellman**
**Tamaño del grupo**
- Clave pública
- Clave privada mínima
- Seguridad clásica
- FN-DH-2048
- 2048 bits
- 225 bits
- 103 bits
- FN-DH-3072
- 3072 bits
- 275 bits
- 128 bits
- FN-DH-4096
- 4096 bits
- 325 bits
- 150 bits
**Tamaño del grupo**
- Clave pública
- Clave privada mínima
- Seguridad clásica
- FN-DH-2048
- 2048 bits
- 225 bits
- FN-DH-3072
- 3072 bits
- 275 bits
- FN-DH-4096
- 4096 bits
- 325 bits
- La clave privada serían los valores  y , los cuales se tienen que escoger de forma uniformemente aleatoria.
- La clave pública son los valores  y  . Los valores  y  son públicos, y se deben de acordar antes de iniciar el protocolo. Normalmente vienen definidos en el estándar según los tamaños de clave que escojamos.
- Diffie-Hellman sobre campos finitos tiene los siguientes tamaños de clave estandarizados:
- (La base generadora  es 2 en todos los tamaños estandarizados ya que facilita mucho los cálculos)

> 🗒️ **Notas:** 21

## Diapositiva 22

**Ejercicios**
**22**
**22**
**22**
**22**
**22**
**22**
- Juan y Pedro acaban de descubrir el intercambio de claves Diffie-Hellman, y han decidido establecer el siguiente protocolo para intercambiar claves utilizando uno de los tamaños de clave estandarizados:
**Analiza las propiedades de seguridad de este esquema.**

> 🗒️ **Notas:** 22

## Diapositiva 23

**Criptografía asimétrica**
**23**
**23**
**23**
**23**
**23**
**23**
**OAEP**
- Para hacer un cifrado seguro (IND-CCA) a partir de una permutación trampa, vamos a utilizar el Optimal Asymmetric Encryption Padding (OAEP), OAEP es comúnmente usado junto a RSA trapdoor permutation, y llamado RSA-OAEP. Este esquema de cifrado crea un string de bits de el mismo tamaño que el módulo al rellenando el mensaje que vamos a cifrar con datos extra y bits generados de forma uniformemente aleatoria, y después lo procesa con la trapdoor permutation de RSA.
- OAEP utiliza un DRBG con una semilla de bits uniformemente aleatoria para asegurar la no maleabilidad y la indistinguibilidad del texto cifrado al aleatorizarlo. Está probado que mientras la TPD que se use cumpla la propiedad de One-Wayness, los bits generados por el DRBG sean impredecibles para un adversario, y la función de hash utilizada sea resistente a colisiones, la construcción criptográfica tendrá la noción de seguridad IND-CCA.
- Nota: Se debe utilizar OAEP siempre que se quiera cifrar con RSA, hacer c = RSA (pk, p) es totalmente inseguro.

> 🗒️ **Notas:** 23

## Diapositiva 24

**Criptografía asimétrica**
**24**
**24**
**24**
**24**
**24**
**24**
**OAEP**
**Para cifrar un mensaje con OAEP:**

> 🗒️ **Notas:** 24

## Diapositiva 25

**Criptografía asimétrica**
**25**
**25**
**25**
**25**
**25**
**25**
**OAEP**
- Como podemos observar, se genera un string de bits aleatorios con un DRBG, y se calcula:                     , dónde  es una constante que viene definida en el estándar de longitud  , y el string de ceros con un uno al final, es el padding necesario, la función   da un output de la misma longitud que . Después calculamos  dónde  da un output de la misma longitud que . Por último, formamos el string  el cual debe de tener el tamaño de entrada de la permutación trampa utilizada, y utilizamos la clave pública para computar  ).

> 🗒️ **Notas:** 25

## Diapositiva 26

**Criptografía asimétrica**
**26**
**26**
**26**
**26**
**26**
**26**
**Curvas Elípticas**
- La criptografía sobre curvas elípticas conocida como ECC (Elliptic Curve Cryptography) es una familia de técnicas de criptografía asimétrica basada en la aritmética de los puntos de una curva elíptica definida sobre un cuerpo finito. A partir de ella se construyen:
- Algoritmos de Intercambio de claves
- Algoritmos de firma digital
- Protocolos criptográficos más complejos
- La principal ventaja de la ECC sobre la criptografía asimétrica clásica (RSA, DH, etc) es que proporciona un nivel de seguridad elevado utilizando claves considerablemente más pequeñas que sistemas clásicos basados en factorización o exponenciación modular. Esa diferencia puede reducir el espacio de almacenamiento, el ancho de banda y el coste de determinadas operaciones.

> 🗒️ **Notas:** 26

## Diapositiva 27

**Criptografía asimétrica**
**27**
**27**
**27**
**27**
**27**
**27**
**Curvas Elípticas: ¿Qué es una curva elíptica?**
- Una curva elíptica es una curva en un plano. Un set de puntos con coordenadas  e  , la ecuación de una curva define todos los puntos que pertenecen a una curva en concreto. En criptografía se trabaja típicamente con un tipo específico de curvas elípticas llamadas curvas de Weierstrass cuya ecuación que las define tiene la forma de:  (forma de Weierstrass) dónde  y  son dos constantes que definen la forma de la curva. Por ejemplo, la curva definida por la ecuación  tiene la forma:

> 🗒️ **Notas:** 27

## Diapositiva 28

**Criptografía asimétrica**
**28**
**28**
**28**
**28**
**28**
**28**
**Curvas Elípticas: ¿Qué es una curva elíptica?**
- En la figura podemos ver todos los puntos que pertenecen a la curva al satisfacer la ecuación que la define, en este curso nos centraremos únicamente en las curvas elípticas que tienen la forma de Weierstrass, pero cabe recalcar que hay muchos otros tipos de curvas elípticas que también se pueden usar para operaciones criptográficas.
- Cabe recalcar que no todos los valores de  producen puntos pertenecientes a la curva, en la curva , para  se obtiene  , ecuación la cual no tiene solución dentro de los números reales. En cambio, para  , tendremos  , que tiene dos soluciones:  e  , lo que significa que la curva es simétrica respecto del eje .

> 🗒️ **Notas:** 28

## Diapositiva 29

**Criptografía asimétrica**
**29**
**29**
**29**
**29**
**29**
**29**
**Curvas Elípticas: ¿Qué es una curva elíptica?**
- La curva anterior era un ejemplo para que quedara claro la estructura de una curva elíptica, pero en el mundo real las curvas que nos interesan en la criptografía son curvas sobre números enteros solo (los cuales excluyen a los decimales). Por ejemplo, la curva definida previamente   sobre  (el set de enteros módulo 191), da como resultado la siguiente curva elíptica:

> 🗒️ **Notas:** 29

## Diapositiva 30

**Criptografía asimétrica**
**30**
**30**
**30**
**30**
**30**
**30**
**Curvas Elípticas: ¿Qué es una curva elíptica?**
- En las curvas expresadas en forma de Weierstrass se pueden realizar de manera sencilla las siguientes operaciones:
- Sumar dos puntos.
- Duplicar un punto.
- Multiplicar un punto por un escalar.
- Estas operaciones se definen mediante fórmulas algebraicas que representan determinadas construcciones y transformaciones geométricas sobre la curva.
- En la práctica toda la criptografía ECC trabaja con coordenadas  e  que son números enteros módulo un primo enorme  (En otras palabras, números en el campo finito ). Al igual que la seguridad en RSA y DH depende del tamaño de los números elegidos, en la criptografía ECC la seguridad depende del número de puntos que tenga una curva elíptica (por regla general, el número de puntos en una curva )

> 🗒️ **Notas:** 30

## Diapositiva 31

**Criptografía asimétrica**
**31**
**31**
**31**
**31**
**31**
**31**
**Curvas Elípticas: Logaritmo discreto**
- Al igual que en Diffie Hellman, dónde es difícil encontrar un exponente  dado una base  , dónde  (problema del logaritmo discreto), en la criptografía ECC hay un problema similar dónde dado un punto base  y un punto  dónde  , se considera un problema difícil encontrar el número , a este problema se le llama el problema del logaritmo discreto sobre curvas elípticas (ECDLP), y a diferencia del problema del logaritmo discreto convencional, te permite trabajar con números mucho más pequeños mientras mantiene un nivel de seguridad similar.
- Toda la seguridad de la ECC se basa en el ECDLP el cual se cree que es difícil. Por regla general, la seguridad computacional en bits de un esquema criptográfico de curva elíptica viene determinada por el primo  que define el módulo, y tiene un nivel de seguridad aproximado de  bits.

> 🗒️ **Notas:** 31

## Diapositiva 32

**Criptografía asimétrica**
**32**
**32**
**32**
**32**
**32**
**32**
**Curvas Elípticas: Diffie Hellman**
- La versión sobre curvas elípticas del protocolo Diffie-Hellman, denominada ECDH, es análoga a la versión clásica de DH, pero opera en un grupo de puntos de una curva elíptica:
- En primer lugar, se establecen unos parámetros públicos comunes. Estos incluyen un campo finito de la forma  , una curva elíptica definida sobre dicho campo y un punto base  de orden . El punto  desempeña un papel similar al del generador utilizado en DH clásico.
- Alice elegiría de forma uniformemente aleatoria un número  y calcularía  (el punto  multiplicado por el entero  , y mandaría  a Bob.
- Bob elegiría de forma uniformemente aleatoria un número  y calcularía  (el punto  multiplicado por el entero  , después calcularía el secreto compartido  , y mandaría  a Alice.
- Alice calcularía el secreto compartido como:
- Ambos derivarían una clave simétrica  a partir de , y después usarían un cifrado autenticado para comunicarse.

> 🗒️ **Notas:** 32

## Diapositiva 33

**Criptografía asimétrica**
**33**
**33**
**33**
**33**
**33**
**33**
**Curvas Elípticas: Diffie Hellman**
- Actualmente ECDH es el algoritmo de intercambio de claves más utilizado, y es el algoritmo precuántico que debes de utilizar cuándo quieras hacer un intercambio de claves a través de un canal inseguro.
- La seguridad computacional de ECDH viene definido por la curva elegida. Tal que:
**Curva elíptica**
- Tamaño de la clave privada
- Tamaño de la clave pública comprimida
- Seguridad clásica
- Secp224r1
- 224 bits
- 232 bits
- 112 bits
- Secp256r1
- 256 bits
- 264 bits
- 128 bits
- secp256k1
- 256 bits
- 264 bits
- 128 bits
- Curve25519
- 256 bits
- 256 bits
- 128 bits
- secp384r1
- 384 bits
- 392 bits
- 192 bits
- Curve448
- 448 bits
- 448 bits
- 224 bits
- secp521r1
- 521 bits
- 536 bits
- 256 bits

> 🗒️ **Notas:** 33

## Diapositiva 34

**11 Firmas digitales**
**34**

## Diapositiva 35

**Firmas Digitales**
**35**
**35**
**35**
**35**
**35**
**35**
- Hasta ahora, nos hemos centrado en resolver el problema del intercambio de una clave simétrica a través de un canal inseguro. Sin embargo, los protocolos estudiados presentan una limitación fundamental: aunque permiten establecer un secreto compartido, no garantizan necesariamente la identidad de las partes que intervienen en la comunicación.
- Como consecuencia, estos protocolos pueden ser vulnerables frente a un atacante activo capaz de interceptar, modificar, eliminar o inyectar mensajes. En particular, si el receptor no puede autenticar al emisor y el emisor tampoco puede autenticar al receptor, un adversario podría hacerse pasar por cualquiera de ellos y situarse en medio de la comunicación.
- Una primera solución podría consistir en utilizar un MAC. Pero lo malo es que un solo MAC permite comprobar tanto la integridad de un mensaje como su procedencia si el emisor y receptor compartan previamente una clave secreta (Volvemos a tener el problema del establecimiento de claves simétricas). Incluso si dispusiéramos de un mecanismo seguro para distribuir las claves, cada nodo de una red necesitaría mantener una clave secreta diferente con cada uno de los demás nodos con los que quisiera comunicarse de manera independiente. En una red formada por  participantes, esto puede requerir hasta  claves compartidas distintas.
- Estas limitaciones ponen de manifiesto la necesidad de un mecanismo de autenticación que no dependa de que cada pareja de participantes comparta previamente un secreto diferente. La criptografía asimétrica proporciona ese mecanismo mediante las firmas digitales.

> 🗒️ **Notas:** 35

## Diapositiva 36

**Firmas Digitales**
**36**
**36**
**36**
**36**
**36**
**36**
**Esquema de firma: definición**
- Un esquema de firma  se define como tres algoritmos eficientes  dónde  es el algoritmo de generación de claves,  es el algoritmo de firma, y  es el algoritmo de verificación de firmas, tal que:
- es un algoritmo probabilístico que no recibe input, y genera como output un par de claves , dónde  sería la clave secreta de firma, y  la clave pública de verificación de firma.
- es un algoritmo probabilístico usado como  ,  es la clave secreta de firma,  es el mensaje que estamos firmando, y  es la firma.
- es un algoritmo determinístico usado como , devuelve o 1 (firma aceptada) o 0 (firma rechazada)
- Todo esquema de firma  debe de cumplir que:

> 🗒️ **Notas:** 36

## Diapositiva 37

**Firmas Digitales**
**37**
**37**
**37**
**37**
**37**
**37**
**Esquema de firma: seguridad EUF-CMA**
- Al igual que los algoritmos MAC, la seguridad de un esquema de firma  viene definida por la noción de seguridad EUF-CMA, la cual recordamos que exige que, aun siendo un adversario capaz de firmar mensajes a su disposición con un oráculo: , el adversario  no puede generar un par  el cual . Formalizando esta definición:
- El retador  usa  para generar un par de claves , después envía  al adversario .
- pide al retador las firmas que quiera sobre mensajes elegidos: los cuales decimos que pertenecen al conjunto  (queried messages).
- El retador devuelve a  las firmas de los mensajes pedidos: .
- El adversario genera un par  y se lo manda al retador.
- El adversario gana si la probabilidad de que el retador acepte no es despreciable, tal que: .

> 🗒️ **Notas:** 37

## Diapositiva 38

**Firmas Digitales**
**38**
**38**
**38**
**38**
**38**
**38**
**Esquema de firma: seguridad EUF-CMA**
**La ventaja del adversario contra el esquema de firma vendría definida por:**
- Si la ventaja es despreciable ( ), podemos afirmar que el esquema de firma  es seguro.

> 🗒️ **Notas:** 38

## Diapositiva 39

**Ejercicios**
**39**
**39**
**39**
**39**
**39**
**39**
- Sea  un esquema de firma seguro, se generan dos pares de claves , , ¿cuáles de los siguientes esquemas de firma son seguros?
- 1.
- dónde  es el mensaje dividido en dos             partes.
- 2.
- 3.

> 🗒️ **Notas:** 39

## Diapositiva 40

**Ejercicios**
**40**
**40**
**40**
**40**
**40**
**40**
- Al igual que los cifrados asimétricos dónde el input space  suele ser pequeño, en muchos esquemas de firma, el input space de firma  es muy pequeño (digamos ). ¿Cómo modificarías el esquema de firma para poder firmar mensajes de longitud arbitraria?
- ¿Es seguro firmar con RSA tal que:  dónde  puede ser cualquier número entre  y ?
- ¿Cómo utilizaríamos la TDP de RSA para crear un esquema de firma EUF-CMA?

> 🗒️ **Notas:** 40

## Diapositiva 41

**Firmas Digitales**
**41**
**41**
**41**
**41**
**41**
**41**
**Propiedad de no repudio**
- Previamente hemos estudiado las propiedades criptográficas de la confidencialidad, integridad y autenticidad. Ahora vamos a introducir una nueva propiedad criptográfica asociada a las firmas digitales: la no repudio.
- La no repudio en las firmas digitales es la propiedad criptográfica que garantiza que el emisor de un mensaje o documento no puede negar legítimamente haberlo firmado, y que el receptor puede demostrar esa autoría ante un tercero (como un juez o un sistema de arbitraje). Funciona de la siguiente manera:
- Alice pone su clave pública de verificación de un esquema de firma elegido dónde previamente se ha ejecutado  de un esquema de firma  en un repositorio público de manera que quede constancia de que  es una clave pública asociada a Alice.
- Alice puede firmar un mensaje   con su  y el algoritmo de firma  , para generar una firma  asociada a ese documento.
- Cualquiera puede validar con la  pública que  es una firma hecha por Alice de  legítima.

> 🗒️ **Notas:** 41

## Diapositiva 42

**Firmas Digitales**
**42**
**42**
**42**
**42**
**42**
**42**
**Propiedad de no repudio**
- El argumento criptográfico y legal que impide que Alice pueda negar la autoría de la firma  se basa en:
- Como solo Alice posee  , y el esquema de firma usado se considera EUF-CMA, solo ella ha podido emitir esa firma válida.
- Si alguien intentara argumentar que  ha sido modificado, la validación de la firma  sobre el mensaje  con  fallaría instantáneamente, por lo que el mensaje firmado es exactamente el mismo que fue firmado por Alice.
- Es computacionalmente imposible adivinar la clave privada a partir de la pública.

> 🗒️ **Notas:** 42

## Diapositiva 43

**Firmas Digitales**
**43**
**43**
**43**
**43**
**43**
**43**
**ECDSA**
- El Elliptic Curve Digital Signature Algorithm (ECDSA) es actualmente uno de los algoritmos de firma digital más utilizados a nivel mundial. Este esquema ha reemplazado en gran medida al estándar DSA definido por el NIST y, en muchos casos, a las firmas basadas en RSA. Su principal ventaja radica en que proporciona un nivel de seguridad equivalente utilizando claves y firmas significativamente más pequeñas, lo que reduce los requisitos de almacenamiento y procesamiento. En la actualidad, ECDSA se emplea ampliamente en protocolos de seguridad como TLS y SSH, y constituye el algoritmo de firma predominante en las blockchains, incluida Bitcoin.

> 🗒️ **Notas:** 43

## Diapositiva 44

**Firmas Digitales**
**44**
**44**
**44**
**44**
**44**
**44**
**ECDSA: generación de claves y firma**
- La generación de claves es bastante más sencilla que en otros algoritmos asimétricos, al igual que en ECDH, la clave pública consiste en un punto generador  de la curva el cual es público y fijo, y un punto  , la clave privada es el número  que multiplica , esta debe de ser generada de forma uniformemente aleatoria. Para generar una firma de un mensaje con su algoritmo de firma , primero hay que hashear el mensaje con una función de hash resistente a colisiones tal que:
- El valor  se interpretará a partir de ahora como un número entero entre  y  (siendo  el número de puntos que pertenecen a la curva, también llamado orden).
- Después se elige un valor de forma uniformemente aleatoria un valor secreto  que también está entre  y , y se calcula:
- un punto en la curva con dos coordenadas  e  , con la coordenada  calculamos los valores:

> 🗒️ **Notas:** 44

## Diapositiva 45

**Firmas Digitales**
**45**
**45**
**45**
**45**
**45**
**45**
**ECDSA: verificación**
- La firma de  con la clave privada  entonces consistirá en los valores , cada uno de los valores tendrá el mismo tamaño que el tamaño de las coordenadas de la curva en bits, si la curva tiene coordenadas de 256 bits, la firma tendrá 256 bits de  y 256 bits de  con un tamaño total de 512 bits.
- Para verificar la firma, primero se calcula otra vez  , después se calcula el valor  como:
- El valor  es el inverso del valor  de la firma, después se calculan los valores :
- ;
- Por último, se calcula un punto  en la curva de acuerdo con la siguiente fórmula:
- La firma se da por buena si la coordenada  de P es la misma que el valor  de la firma.

> 🗒️ **Notas:** 45

## Diapositiva 46

**Firmas Digitales**
**46**
**46**
**46**
**46**
**46**
**46**
**ECDSA**
**Explicación de porque esto funciona:**
- El proceso funciona porque al substituir  en la fórmula, tenemos:
- Y si desarrollamos :
- Esto nos dice que  es igual a el valor  escogido de forma uniformemente aleatoria en el proceso de firma  , y que , es decir, tanto en el algoritmo de verificación como en el algoritmo de firma se calcula el mismo punto , y en el algoritmo de verificación se comprueba que la coordenada  del punto en la curva  es igual que la coordenada  en la firma.

> 🗒️ **Notas:** 46

## Diapositiva 47

**Ejercicios**
**47**
**47**
**47**
**47**
**47**
**47**
**¿Qué ventajas y desventajas tiene ECDSA sobre RSA como esquema de firma?**
- ¿Qué pasaría si la función hash que utilizamos en ECDSA no tiene resistencia a colisiones, pero si tiene resistencia a segundas preimágenes?¿Las firmas previamente realizadas seguirían siendo seguras?
- ECDSA es un esquema de firma aleatorizado dónde firmar dos veces el mismo mensaje, siempre dará dos firmas diferentes, esto requiere el uso de un generador de números seguro para poder firmar mensajes. Explica que pasaría si simplemente el nonce secreto  fuera parte de la clave privada, lo generara , y lo reutilizáramos para firmar varios mensajes junto a .

> 🗒️ **Notas:** 47

## Diapositiva 48

**Firmas Digitales**
**48**
**48**
**48**
**48**
**48**
**48**
**WOTS**
- Winternitz One Time Signature (WOTS) es un esquema de firma digital de un solo uso basado exclusivamente en funciones hash. Su seguridad se basa en las propiedades de las funciones de hash criptográficas. WOTS está parametrizado con:
- : una función hash criptográfica
- : longitud de salida en bytes de
- : número de cadenas hash utilizadas
- : parámetro de Winternitz, suele ser una potencia de 2
- Primero se elige una función de hash segura , y el parámetro  que permite un trade-off entre la longitud de las cadenas de hash utilizadas, y el tamaño de la firma y las claves.
- Se calcula el parámetro  de acuerdo con las fórmulas:

> 🗒️ **Notas:** 48

## Diapositiva 49

**Firmas Digitales**
**49**
**49**
**49**
**49**
**49**
**49**
**WOTS: generación de claves**
**Ahora se genera de forma uniformemente aleatoria la clave privada:**
- dónde cada  tiene  bytes de longitud, y después la clave pública
- a partir de la clave privada, para ello evaluamos  sobre cada subclave privada  un número total de  veces, por ejemplo, si  :

> 🗒️ **Notas:** 49

## Diapositiva 50

**Firmas Digitales**
**50**
**50**
**50**
**50**
**50**
**50**
**WOTS: firma**
**Para firmar un mensaje  , calculamos , y ponemos  en base  tal que:**
- Después calculamos un checksum (Un pseudohash):
- La longitud de  es  ,  también se escribe en base  , y se concatena con  en base  también. Para generar la firma aplicamos  sobre cada  un número total de  veces, calculando de esta manera eslabones intermedios en la cadena de hashes. El conjunto de estos valores intermedios es la firma:
- La firma al igual que la clave pública y la secreta, tendrá una longitud de:  bytes.

> 🗒️ **Notas:** 50

## Diapositiva 51

**Firmas Digitales**
**51**
**51**
**51**
**51**
**51**
**51**
**WOTS: verificación**
**Para verificar el mensaje, un verificador simplemente:**
- Calcula , y lo escribe en base  tal que:
- Calcula sobre cada eslabón de la firma  la función hash  un total de  veces.
- Comprueba si el final de cadena resultante tiene el mismo valor que la clave pública , si todas las cadenas acaban en un valor similar a su  correspondiente, se acepta la firma, si no, se rechaza.
- El nivel de seguridad computacional del esquema es de  bits, y viene definido por la función de hash  utilizada.

> 🗒️ **Notas:** 51

## Diapositiva 52

**Firmas Digitales**
**52**
**52**
**52**
**52**
**52**
**52**
**WOTS+ , una mejora sobre WOTS**
- WOTS+ es una mejora de WOTS que introduce técnicas de aleatorización mediante máscaras (bitmasks) en cada paso de las cadenas hash. Esto evita que un atacante pueda explotar ciertas propiedades estructurales de la función hash o reutilizar información parcial obtenida de diferentes firmas.
- Gracias a esta modificación, WOTS+ reduce los requisitos criptográficos sobre la función hash subyacente y proporciona pruebas de seguridad más sólidas frente a ataques adaptativos. Por ello, WOTS+ es considerado más seguro y es el esquema utilizado en sistemas modernos basados en árboles de Merkle como XMSS y SPHINCS+, que han sido estandarizados para aplicaciones post-cuánticas.

> 🗒️ **Notas:** 52

## Diapositiva 53

**Ejercicios**
**53**
**53**
**53**
**53**
**53**
**53**
- ¿Por qué el esquema WOTS se vuelve inseguro completamente si se reutiliza la misma clave privada para firmar varios mensajes?

> 🗒️ **Notas:** 53

## Diapositiva 54

**Firmas Digitales**
**54**
**54**
**54**
**54**
**54**
**54**
**XMSS: de WOTS+ a XMSS**
- El problema principal de WOTS+ es que cada par de claves WOTS+ solo debe utilizarse para firmar un mensaje, mientras que su ventaja principal es que como su seguridad recae en las funciones hash, este es resistente a ataques de adversarios post cuánticos. XMSS permite convertir un esquema de firma de un solo mensaje, en un esquema de firma de varios mensajes. Para ello:
- Se utiliza un PRG para generar  claves privadas de WOTS+ a partir de una semilla secreta
- Se calculas las  claves públicas correspondientes a las  claves privadas
- Cada clave pública de WOTS+ se comprime mediante un “L-tree” para obtener una hoja de un árbol de Merkle
- Cada nodo del árbol se construye desde la base aplicando una función hash de forma recursiva, tal que cada nodo se construye :
- La raíz del árbol actúa como clave pública global de XMSS, de tal manera que el árbol de Merkle autentica todas las claves públicas de XMSS mediante una raíz única
- Cada una de las claves privadas generadas con el PRG se usará para firmar hasta  mensajes.

> 🗒️ **Notas:** 54

## Diapositiva 55

**Firmas Digitales**
**55**
**55**
**55**
**55**
**55**
**55**
**XMSS: árbol de Merkle**

> 🗒️ **Notas:** 55

## Diapositiva 56

**Firmas Digitales**
**56**
**56**
**56**
**56**
**56**
**56**
**XMSS: firma**
**Para firmar un mensaje :**
- Se selecciona el índice  correspondiente a la siguiente clave privada WOTS+ disponible
- Se calcula el hash del mensaje:
- Se firma el mensaje con la clave privada correspondiente
- A la firma, se le incluye el camino de autenticación desde la hoja de la clave pública correspondiente a la clave privada que estamos usando, hasta en nodo raíz de el árbol de Merkle
- Se actualiza el índice  para que la siguiente vez que firmemos, utilicemos la siguiente clave privada.

> 🗒️ **Notas:** 56

## Diapositiva 57

**Firmas Digitales**
**57**
**57**
**57**
**57**
**57**
**57**
**XMSS: verificación**
**Para verificar un mensaje :**
- Se reconstruye la clave pública de WOTS+ a partir del mensaje firmado y la firma.
- Se comprime la clave pública de WOTS+ con un L-tree para obtener la hoja de el árbol de Merkle correspondiente.
- Usando el camino de autenticación , se recalcula la hoja raíz de el árbol de Merkle
- Se comprueba si la raíz calculada es igual a la raíz almacenada (la clave pública de XMSS) para verificar la firma.

> 🗒️ **Notas:** 57

## Diapositiva 58

**Pequeño Anexo:  P vs NP**
**58**
**58**
**58**
**58**
**58**
**58**
- El problema P frente a NP es una de las grandes preguntas abiertas de la informática teórica. De forma simplificada, P es la clase de problemas que un ordenador puede resolver en tiempo polinómico, mientras que NP es la clase de problemas cuyas soluciones afirmativas pueden verificarse en tiempo polinómico cuando se proporciona un certificado adecuado. Es importante señalar que NP no significa “tiempo no polinómico”, sino nondeterministic polynomial time. Tampoco se ha demostrado que los problemas de NP no puedan resolverse en tiempo polinómico, pues esa es precisamente la cuestión que plantea P frente a NP. Por ejemplo, encontrar la combinación correcta de un candado puede ser difícil, pero comprobar que una combinación concreta funciona es inmediato. La pregunta es si todos los problemas cuyas soluciones pueden verificarse eficientemente también pueden resolverse eficientemente. Si fuera así, tendríamos P = NP, de lo contrario, existirían problemas cuyas soluciones serían fáciles de comprobar, pero difíciles de encontrar.
- Esta distinción es fundamental para la criptografía, ya que muchos sistemas criptográficos dependen de una asimetría computacional: realizar una operación debe ser sencillo, pero invertirla sin conocer determinada información secreta debe resultar extremadamente difícil. Si se demostrara que P = NP y, además, se descubrieran algoritmos suficientemente prácticos, buena parte de la criptografía basada en problemas computacionalmente difíciles quedaría amenazada. Sin embargo, demostrar que P ≠ NP tampoco probaría automáticamente que un algoritmo criptográfico concreto fuera seguro. La seguridad de cada sistema depende de hipótesis matemáticas específicas, de los parámetros empleados, de su implementación y de que no existan ataques especializados más eficientes.

> 🗒️ **Notas:** 58

## Diapositiva 59

**Pequeño Anexo:  P vs NP**
**59**
**59**
**59**
**59**
**59**
**59**
- La seguridad de la permutación con trampa de RSA está relacionada con la dificultad de factorizar números compuestos grandes. Dados dos números primos y, es sencillo calcular su producto. Sin embargo, dado únicamente , se considera difícil recuperar los factores  y . En la actualidad no se conoce ningún algoritmo clásico que permita factorizar enteros generales en tiempo polinómico, aunque tampoco se ha demostrado que tal algoritmo no pueda existir.
- Diffie-Hellman, por su parte, se basa en el problema del logaritmo discreto y en otros problemas relacionados. Dados un generador , un exponente secreto  y un módulo primo , es sencillo calcular:         . En cambio, dados ,  y , se considera computacionalmente difícil recuperar .

> 🗒️ **Notas:** 59

## Diapositiva 60

**Ejercicios**
**60**
**60**
**60**
**60**
**60**
**60**
- Para cada situación, decide si utilizarías: cifrado simétrico, cifrado asimétrico, función hash, código de autenticación de mensajes, MAC, firma digital, intercambio de claves, una combinación de varias.
- Situaciones:
- Cifrar un disco duro de 2 TB.
- Enviar una clave secreta a un servidor con el que nunca te has comunicado.
- Comprobar que una actualización fue publicada por el fabricante.
- Proteger diez millones de mensajes por segundo entre dos servidores.
- Verificar que un archivo descargado no se ha modificado accidentalmente.
- Verificar que un archivo procede de una persona concreta.
- Almacenar contraseñas.
- Establecer una sesión segura entre un navegador y un servidor.
- Cifrar una copia de seguridad que solo tú debes poder recuperar.
- Permitir que cualquiera verifique un documento, pero que solo una persona pueda firmarlo.

> 🗒️ **Notas:** 60

