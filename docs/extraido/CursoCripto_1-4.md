# CursoCripto_1-4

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

## Diapositiva 2

**01 Introducción**
**2**

## Diapositiva 3

- El objetivo de este curso es dotar al alumnado de las competencias esenciales en criptografía aplicada para abordar adecuadamente el desarrollo de proyectos que requieren el uso de técnicas, algoritmos y prácticas criptográficas.
- La criptografía es una herramienta indispensable que se utiliza para proteger la información en los sistemas informáticos. Se utiliza en todas partes y la emplean a diario miles de millones de personas en todo el mundo. Se utiliza para proteger los datos en reposo y los datos en tránsito. Los sistemas criptográficos forman parte integral de los protocolos estándar, sobre todo del protocolo Transport Layer Security (TLS), lo que facilita relativamente la incorporación de un cifrado robusto en una amplia gama de aplicaciones. Aunque es extremadamente útil, la criptografía también es muy frágil. El sistema criptográfico más seguro puede fallar espectacularmente por un solo error de especificación o de programación. Ninguna cantidad de pruebas unitarias revelará una vulnerabilidad de seguridad en un sistema criptográfico. En cambio, para argumentar que un sistema criptográfico es seguro, nos basamos en modelos matemáticos y demostraciones que muestren que un sistema concreto cumple las propiedades de seguridad que se le atribuyen. A menudo necesitamos introducir ciertas suposiciones plausibles para que nuestros argumentos de seguridad sean válidos.
- En este curso veremos que es la criptografía, que propiedades de seguridad nos brinda, que tipos de algoritmos se utilizan para según que funcionalidades, y como los protocolos criptográficos más seguros pueden ser rotos de forma trivial ante el más mínimo error de implementación.
**Introducción del curso**
**3**
- “There are two types of cryptography: one that will prevent your little sister from reading your files, and one that will prevent major governments from reading them.”
- “Cryptography is typically bypassed, not penetrated.”
- “Cryptography succeeds where major government organizations have failed: keeping a secret secret.”
- “Companies and governments want you to be secure, but not against them.”
**Quotes que me gustansobre criptografía:**

> 🗒️ **Notas:** 3

## Diapositiva 4

- La criptografía nació cuándo alguien tenía un secreto y otro alguien quería escucharlo. Los egipcios y griegos ya escondían mensajes con trucos y símbolos, algunos eran tan creativos que hoy diríamos “esto no es seguridad, es decoración con intención”.
- Los espartanos usaban la scítala, enrollaban una tira de cuero en un palo para descifrar un mensaje, si el palo no era muy preciso, a veces quedaba una frase tipo: “RXUNION MQÑANO”, y les tocaba adivinar el significado con fé e intuición.
**Historia de la criptografía**
**Julio Cesar**
**4**

> 🗒️ **Notas:** 4

## Diapositiva 5

- Después un tal Julio Cesar inventó el “cifrado de ejemplo para principiantes”, para ello desplazaba las letras de un alfabeto un número fijo de veces (cifrado monoalfabético). Este cifrado fue un éxito y mantuvo información crítica secreta durante siglos, hasta que alguien que sabía leer y contar (un set de conocimientos muy poco común en la época) se dio cuenta que contar letras no es tan difícil.
- En la edad media los árabes inventan el análisis de frecuencias, básicamente alguien pensó: “si una letra sale mucho, probablemente sea una vocal o consonante muy usada”, fue como describir que el secreto de muchas cartas cifradas era simplemente estadística y ver que carácter aparece más.
**Historia de la criptografía**
**Julio Cesar**
**5**

> 🗒️ **Notas:** 5

## Diapositiva 6

- En el siglo XV, Giovan Battista Belasso vio el cifrado de César y decidió mejorarlo substancialmente, para ello decidió que en vez de desplazar todas las letras del mensaje un número fijo de veces, ahora cada letra se desplazaría un número variable de veces en función de una clave (cifrado polialfabético) esta mejora substancial sobre el cifrado de Cesar que entonces ya tenía 1500 años de antigüedad logró multiplicar la complejidad del cifrado sin perder sencillez. Este cifrado fue irrompible durante siglos y se vendió como “el cifrado indescifrable” hasta que dejó de serlo en el siglo XIX. Posdata: este cifrado se ha conocido toda la vida como cifrado de Vinegère al ser publicado inicialmente por Blaise de Vinegère
**Historia de la criptografía**
**Julio Cesar**
**6**

> 🗒️ **Notas:** 6

## Diapositiva 7

- En el siglo XX se produjo el máximo crecimiento en el ámbito criptográfico hasta la fecha gracias a la segunda guerra mundial. Entra en escena la máquina Enigma: engranajes, rotores y un aire de “esto no lo rompe nadie”. Entonces llega un equipo de criptógrafos matemáticos con Alan Turing como figura clave y logran romperla creando uno de los primeros ordenadores programables de la historia (Sí, el padre de la informática antes que informático fue criptógrafo). Lo importante aquí es que la criptografía deja de ser “manual con lápiz” a ser algo industrial, con esto la información se convierte en un campo de batalla.
**Historia de la criptografía**
**7**

> 🗒️ **Notas:** 7

## Diapositiva 8

- Poco a poco, la criptografía fue desapareciendo del ámbito público para quedar relegada al interior de organizaciones gubernamentales dedicadas a la inteligencia y contrainteligencia. Entre ellas, la más relevante fue la Agencia de Seguridad Nacional (NSA) de los Estados Unidos. Desde comienzos de la década de 1950 hasta mediados de la de 1970, la NSA monopolizó y bloqueó por completo la publicación de cualquier avance en el campo de la criptografía. Este control se logró con éxito mediante la implantación de un riguroso plan de censura del conocimiento criptográfico (considerado entonces como equiparable a un armamento gubernamental), así como a través de una elevada remuneración de sus empleados, estrategia que resultó altamente eficaz y evidenció que unas condiciones laborales adecuadas reducen significativamente el riesgo de filtración de información.
- Finalmente, a partir de mediados de la década de 1970, la NSA comenzó a publicar “estándares de cifrado” destinados a su utilización por la población civil. La filosofía subyacente a dichos estándares ha sido siempre la misma: el cifrado debía ser lo suficientemente robusto como para permitir a un civil proteger su información frente a otros civiles, pero no tan seguro como para impedir el acceso a dicha información por parte de las agencias gubernamentales.
**Historia de la criptografía**
**8**

> 🗒️ **Notas:** 8

## Diapositiva 9

**Historia de la criptografía**
**9**
- De este modo surgieron diversos estándares públicos, como el DES (Data Encryption Standard).
- La filosofía de “solo yo puedo romperlo, por lo tanto, es seguro” perdió relevancia entre las agencias de seguridad de los países más influyentes cuando advirtieron que otras agencias de seguridad podían vulnerar los algoritmos utilizados por los ciudadanos y obtener ventajas estratégicas. En consecuencia, se adoptó la filosofía de “algoritmo seguro que nadie puede romper”, lo que incrementó de forma notable la seguridad de los algoritmos públicos. Gracias a ello, las agencias de inteligencia extranjeras dejaron de poder leer los textos cifrados de los ciudadanos de un país; sin embargo, las agencias gubernamentales del propio país podían seguir accediendo a dichos textos cifrados mediante la instalación de backdoors secretos en las implementaciones criptográficas.
- Con el avance de las comunicaciones y la digitalización progresiva de la vida cotidiana, la criptografía pasó de ser una herramienta de nicho reservada a diplomáticos, militares y personas que escribían cartas como si fueran guiones de espionaje a convertirse en un instrumento potencialmente universal. Y, como suele ocurrir cuando una tecnología permite a la ciudadanía hacer algo sin pedir permiso, la reacción institucional fue, en no pocas ocasiones, una mezcla de prudencia, ansiedad y vocación normativa. En términos estrictamente formales, los gobiernos han justificado históricamente sus esfuerzos de control del cifrado invocando objetivos legítimos: seguridad nacional, prevención del delito, persecución del terrorismo, y una lista de propósitos tan impecables que casi dan ganas de aplaudir con moderación.
- Actualmente vivimos un momento de oro en la investigación criptográfica, la amenaza no inminente del ordenador post-cuántico, que supondría la consecuente ruptura de varios algoritmos públicos, ha permitido que aumente enormemente la inversión en investigación criptográfica de algoritmos post-cuánticos.

> 🗒️ **Notas:** 9

## Diapositiva 10

- Un cifrado ε, está definido matemáticamente sobre  siendo  todo el conjunto de claves posibles,  todo el conjunto de plaintexts posibles (texto en claro), y  todo el conjunto de ciphertexts posibles (textos cifrados). está compuesto por un par de algoritmos eficientes  tal que:
- Como podemos suponer, los cifrados antiguos estaban limitados a las operaciones que podías hacer con un papel y un lápiz, por ello debían ser simples, y su seguridad estaba limitada a las operaciones que se podían hacer de forma viable con papel y lápiz (mayoritariamente substituciones polialfabéticas). En los cifrados de Cesar y Vigenère, la substitución era una rotación en el alfabeto cifrado.
- La substitución de un cifrado seguro, no puede ser cualquier substitución, debe de ser una permutación, por ejemplo, una substitución que transforma las letras A, B, C, D en D, B, A, C es una permutación, pero una que transforma A, B, C, D en B, D, A, A no es una permutación porque C y D se mapean en A. Adicionalmente no nos vale cualquier permutación. Necesitamos que sea una permutación segura. Para ello debe de satisfacer:
- La permutación usada debe de ser determinada por la clave
- Diferentes claves deben de dar diferentes permutaciones
- La permutación debe de parecer “aleatoria” (profundizaremos más en esto próximamente)
**¿Qué es un cifrado?**
**10**
**10**

> 🗒️ **Notas:** 10

## Diapositiva 11

- Para saber relativizar la seguridad de un cifrado, tenemos que saber que se considera un cifrado perfecto. Un cifrado perfecto provee de la noción de seguridad de perfect secrecy , lo cual significa que aún si un adversario tiene capacidad de computación ilimitada, no puede aprender nada del plaintext a partir del ciphertext excepto su longitud.
- El cifrado perfecto más famoso es el one time pad . Su funcionamiento es trivial:
- Tomamos una clave dónde  , y ciframos tal que:
- dónde el signo significa el XOR lógico bit a bit, definido como:
- Para descifrar el ciphertext, es tan trivial como: . Podemos verificar que esto es cierto porque , y siempre será 0.
- ¿Porque el one time pad ofrece el secreto perfecto?
- El motivo es tan simple como que en cualquier cifrado perfecto, se cumple que:
- Sea ε  un cifrado de Shannon definido sobre  , consideramos un experimento probabilístico dónde la variable aleatoria  está distribuida uniformemente sobre el espacio de clave , si para todo  y todo se cumple que:
**¿Qué es un cifrado?**
**11**

> 🗒️ **Notas:** (Preguntar si quieren la demostración del  xor ) PREGUNTAR PORQUE SI EL ONE TIME PAD ES PERFECTO, NO SE USA SIMPLEMENTE EL ONE TIME PAD SIEMPRE PARA SECURIZAR LAS COMUNICACIONES.  11

## Diapositiva 12

**¿Qué es un cifrado?**
**12**
- Explicado de forma más sencilla, sabemos que el XOR bit a bit de una variable uniformemente aleatoria definida sobre  con una variable fija no aleatoria definida sobre  da de resultado una variable  distribuida uniformemente sobre  , Por lo que en el caso del cifrado perfecto dónde  , saber  no da ninguna información sobre  más allá de su longitud en bits.
- Por el ejemplo, si tiene 128 bits, eso significa que tiene 128 bits también. Por lo que hay  posibles para un , con lo que el atacante no tendría ninguna información de  a partir de solo . Esto No se cumpliría para un cifrado no perfecto dónde por ejemplo las claves tienen 64 bits y por ello hay  claves posibles, ya que podemos descartar  posibles dado , ya que solo hay  posibles claves.
- ¿Porque si el ONE TIME PAD es perfecto,no se usa simplemente el one time padsiempre para securizar las comunicaciones?
**?**
- ¿Si el one-time pad es el cifrado perfecto, cual sería el cifrado más inseguro posible?
**?**

> 🗒️ **Notas:** (Preguntar si quieren la demostración del  xor ) PREGUNTAR PORQUE SI EL ONE TIME PAD ES PERFECTO, NO SE USA SIMPLEMENTE EL ONE TIME PAD SIEMPRE PARA SECURIZAR LAS COMUNICACIONES.  12

## Diapositiva 13

**Sea**
- Definimos el siguiente cifrado sobre  :
- ¿Tiene este cifrado la noción de seguridad de perfect secrecy?
**Ejercicio**
**13**
**13**
**13**
**13**
**13**
**13**

> 🗒️ **Notas:** 13

## Diapositiva 14

**02 Seguridad criptográfica**
**14**

## Diapositiva 15

- Ahora que sabemos que los cifrados clásicos son inseguros, y que los cifrados con perfect secrecy no son usables en el mundo real, tendremos que sacrificar un poco de la seguridad si queremos cifrados seguros y usables. Pero ¿Que significa que un cifrado es seguro y usable?
- De forma obvia pero informal, se diría: “que un adversario no pueda descifrar los mensajes”.
- Una forma más formal de describir un cifrado seguro sería: “Un cifrado es seguro aún si dado un gran número de pares de plaintext-ciphertext, no se puede aprender nada del comportamiento del cifrado cuando se aplique a otros plaintexts o ciphertexts”. Esto da pie a las siguientes cuestiones:
- ¿Como consigue el atacante el número de pares plaintext-ciphertext?, esto vendrá definido por lo que llamamos attack models o modelos de ataque. Estos describen que puede y que no puede hacer un adversario.
- ¿Qué se puede “aprender” del cifrado, y cuál es el “comportamiento del cifrado”?  Esto está definido en las security goals o metas de seguridad. Estas describen que se considera un ataque exitoso.
- Los modelos de ataque siempre van acompañados de metas de seguridad, como en toda arquitectura de seguridad, no se puede afirmar que algo sea seguro sin explicar contra quién, o de que está protegido. Una noción de seguridad o security notion es la combinación de un modelo de ataque con una meta de seguridad. Afirmaremos que un cifrado cumple con una noción de seguridad si un atacante atacando de acuerdo a un modelo de ataque, no puede conseguir romper la meta de seguridad con una probabilidad significante.
**Seguridad criptográfica**
**15**
**15**
**15**

> 🗒️ **Notas:** 15

## Diapositiva 16

**Los objetivos de los modelos de ataque son:**
- Establecer requisitos para los criptógrafos que diseñan algoritmos criptográficos para que entiendan contra que ataques se tienen que proteger.
- Dar directrices a diseñadores de criptografía aplicada sobre si es seguro o no usar un cifrado en un entorno concreto.
- Dar pistas a los criptoanalistas sobre si un ataque es o no es válido (Un ataque sólo es válido si es viable en el modelo de ataque considerado)
- Los modelos de ataque no tienen por qué representar la realidad con exactitud, lo importante es que no subestimen las capacidades de un atacante, sobrestimar las capacidades de un atacante es algo bueno, hacedme caso que solo los criptógrafos paranoicos sobreviven en este mundo.
- El Principio de Kerckhoff también conocido como: “El principio más ignorado del mundo por las agencias de seguridad gubernamentales”, demuestra que la seguridad de un cifrado debe recaer solo en que la clave sea secreta, y no en que el diseño del cifrado sea secreto. Esto evita la falsa sensación de seguridad que proporciona que un cifrado sea irrompible porque “no se conoce su diseño”. Algo parecido es si en la vida real te aseguran que este paraguas te para la lluvia solo si no llueve.
- Dicho esto, todos los modelos de ataque que usaremos en este curso van a seguir el principio de Kerckhoff.
**Modelos de ataque:**
**16**
**16**
**16**
**16**
**16**
**16**

> 🗒️ **Notas:** 16

## Diapositiva 17

- En los modelos de caja negra el cifrado actúa como una caja mágica dónde dentro hay un gnomo que realiza operaciones, y nosotros desconocemos que operaciones está haciendo, se diferencias dos ramas principales, ataques pasivos dónde solo podemos ver lo que sale de la caja negra, y ataques activos dónde además podemos interactuar con la caja negra.
- Hay innumerables modelos de caja negra, aquí listaré algunos de los más importantes del más débil a el más fuerte:
- Ciphertext-only attack (COA): El adversario solo pueden observar los ciphertexts que salen de la caja negra, modelo de ataque pasivo.
- Known-plaintext attack (KPA): El adversario pueden observar los textos cifrados que salen de la caja negra, y sus plaintexts asociados, también es un modelo de ataque pasivo.
- Choosen-plaintext attack (CPA): El adversario puede realizar peticiones de cifra de plaintexts de su elección, y observar los ciphertexts resultantes. Modelo de ataque activo.
- Choosen-ciphertext attack (CCA): El adversario puede realizar peticiones de cifra de plaintext, y descifrado de plaintext y observar sus resultados. Modelo de ataque activo.
**Modelos de caja negra:**
**17**
**17**
**17**
**17**
**17**
**17**

> 🗒️ **Notas:** 17

## Diapositiva 18

**Modelos de caja negra:**
**18**
**18**
**18**
**18**
**18**
**18**

> 🗒️ **Notas:** 18

## Diapositiva 19

- En los modelos de caja gris, el adversario tiene acceso a la implementación del cifrado. Esto hace que los modelos de caja gris sean más realistas que los modelos de caja negra para aplicaciones como tarjetas inteligentes, sistemas integrados y sistemas virtualizados, a los que los atacantes suelen tener acceso físico y, por lo tanto, pueden manipular el funcionamiento interno de los algoritmos. Los modelos de caja gris son mucho más dificil de modelar con precisión que los modelos de caja negra porque dependen de propiedades físicas analógicas en vez de los inputs y outputs de un algoritmo. Y la historia de la criptografía a menudo nos ha demostrado que la teoría criptográfica no suele plasmar correctamente la complejidad del mundo real.
- Se dividen en dos grupos:
**Modelos de caja gris:**
**19**
**19**
**19**

> 🗒️ **Notas:** 19

## Diapositiva 20

**Modelos de caja gris:**
**20**
**20**
**20**
**Ataques no invasivos o de canal lateral:**
- Los ataques de canal lateral observan y miden características analógicas que fugan datos críticos de un cifrado sin alterar su integridad. En el caso de las implementaciones puramente de software, los canales laterales típicos son el tiempo de ejecución y el comportamiento del sistema que rodea al cifrado, como los mensajes de error, los valores de retorno y las ramificaciones. En el caso de las implementaciones en tarjetas inteligentes, por ejemplo, los atacantes que utilizan canales laterales miden el consumo de energía, las emanaciones electromagnéticas (tempest) o el ruido acústico.

> 🗒️ **Notas:** 20

## Diapositiva 21

**Modelos de caja gris:**
**21**
**21**
**21**
**Ataques invasivos:**
- Los ataques invasivos son una clase de ataques contra implementaciones de cifrado que son más potentes que los ataques de canal lateral y resultan más costosos, ya que a menudo requieren equipos sofisticados. Se pueden llevar a cabo ataques básicos de canal lateral con un ordenador estándar y un osciloscopio comercial, pero los ataques invasivos pueden requerir herramientas como un microscopio de alta resolución y un laboratorio químico. Los ataques invasivos consisten en todo un conjunto de técnicas y procedimientos, entre los que se incluyen el uso de ácido nítrico para retirar el encapsulado de un chip, la obtención de imágenes microscópicas, la ingeniería inversa parcial y la modificación del comportamiento del chip mediante técnicas como la inyección de fallos por láser y las inyecciones electromagnéticas (fault injection).

> 🗒️ **Notas:** 21

## Diapositiva 22

- One wayness (OW): significa que el proceso de cifrar un mensaje es fácil, pero el proceso inverso, descifrarlo sin la clave correcta, es prácticamente imposible desde el punto de vista computacional.
- Indistinguishability (IND): Los textos cifrados de un cifrado que cumple esta propiedad deben de ser indistinguibles de strings verdaderamente aleatorios.
- Nonmalleability (NM): Dado un texto cifrado , no debería de ser posible crear otro texto cifrado , cuyo plaintext  este relacionado de ninguna manera significativa con
- Existential Unforgeability (EUF): aunque un atacante pueda pedir al sistema etiquetas/firmas válidas para mensajes de su elección (es decir, tenga acceso a un “oráculo” de firmado/autenticación), le debe resultar prácticamente imposible fabricar una etiqueta/firma válida para algún mensaje nuevo que no haya consultado antes.
**Metas de seguridad:**
**22**
**22**
**22**
**22**
**22**
**22**

> 🗒️ **Notas:** 22

## Diapositiva 23

- Las metas de seguridad solo son útiles cuando son combinadas con un modelo de ataque, tal que, por ejemplo:
**Nociones de seguridad:**
**23**
**23**
**23**
**OW-COA(One-Way under Ciphertext-Only Attack):**
- Idea: la cifra debe ser “difícil de invertir” viendo solo el/los cifrados.
- Qué exige: dado un conjunto de mensajes cifrados  (normalmente de un mensaje “aleatorio” o desconocido), un atacante no debería poder recuperar el plaintext asociado a cualquiera de estos ciphertexts con ventaja no despreciable.
- Nota: es una noción débil: que no puedas recuperar el mensaje no implica necesariamente que no aprendas “algo” sobre él.

> 🗒️ **Notas:** (PREGUNTAR A LOS ALUMNOS SI EL TWO TIME PAD ES IND-KPA, PREGUNTAR TAMBIÉN SI ES OW-COA) (PREGUNTAR SI ¿IND-CPA IMPLICA NM-CPA?, Y ¿NM-CPA IMPLICA IND-CPA?, ¿ES LO MISMO IND-CCA y NM-CCA?) 23

## Diapositiva 24

- Las metas de seguridad solo son útiles cuando son combinadas con un modelo de ataque, tal que, por ejemplo:
**Nociones de seguridad:**
**24**
**24**
**24**
**IND-KPA(Indistinguishability under Known-Plaintext Attack)**
- Idea: aunque el atacante conozca algunos pares  (mensajes y sus cifrados reales), no debe poder distinguir mensajes cifrados nuevos de strings verdaderamente aleatorios.
- Qué exige (intuición): el adversario, tras ver esos pares conocidos. Recibirá dos mensajes  , uno es un ciphertext de un plaintext desconocido por el adversario, y otro es un string aleatorio, si el atacante no es capaz de distinguir cuál de los dos mensajes es el ciphertext y cuál es el string aleatorio con probabilidad mayor o menor a ½, decimos que cifrado cumple IND-KPA.
- Nota: es una noción más fuerte que OW-COA, pero sigue sin ser suficiente en la mayoría de los casos del mundo real.

> 🗒️ **Notas:** (PREGUNTAR A LOS ALUMNOS SI EL TWO TIME PAD ES IND-KPA, PREGUNTAR TAMBIÉN SI ES OW-COA) (PREGUNTAR SI ¿IND-CPA IMPLICA NM-CPA?, Y ¿NM-CPA IMPLICA IND-CPA?, ¿ES LO MISMO IND-CCA y NM-CCA?) 24

## Diapositiva 25

- Las metas de seguridad solo son útiles cuando son combinadas con un modelo de ataque, tal que, por ejemplo:
**Nociones de seguridad:**
**25**
**25**
**25**
**NM-CPA(Non-Malleability under Chosen Plaintext Attack)**
- Idea: el atacante no debe poder manipular un cifrado para producir otro cifrado cuyo descifrado esté relacionado con el original.
- Qué exige: incluso con acceso a un oráculo de cifrado (CPA), al recibir un reto , el adversario no puede generar un cifrado diferente  tal que tenga alguna relación no trivial con  (según una relación que el atacante intenta explotar).

> 🗒️ **Notas:** (PREGUNTAR A LOS ALUMNOS SI EL TWO TIME PAD ES IND-KPA, PREGUNTAR TAMBIÉN SI ES OW-COA) (PREGUNTAR SI ¿IND-CPA IMPLICA NM-CPA?, Y ¿NM-CPA IMPLICA IND-CPA?, ¿ES LO MISMO IND-CCA y NM-CCA?) 25

## Diapositiva 26

- Las metas de seguridad solo son útiles cuando son combinadas con un modelo de ataque, tal que, por ejemplo:
**Nociones de seguridad:**
**26**
**26**
**26**
**IND-CPA(Indistinguishability under plaintext attack)**
- Idea: También conocida como seguridad semántica, es la noción de seguridad estándar que se pide a cualquier cifrado hoy en día. Captura la intuición de que los textos cifrados no deben de dar ninguna información sobre los textos en claro.
- Qué exige: Ningún adversario debe ser capaz de distinguir con ventaja no despreciable el cifrado de un mensaje de el cifrado de otro mensaje  de la misma longitud, incluso teniendo acceso a un oráculo de cifrado que cifra cualquier mensaje que el adversario elija.
- Nota: Como veremos más adelante, para conseguir esta noción de seguridad es necesario que al cifrar dos veces el mismo mensaje nos de dos ciphertext diferentes, esto se conoce como randomized encryption.

> 🗒️ **Notas:** (PREGUNTAR A LOS ALUMNOS SI EL TWO TIME PAD ES IND-KPA, PREGUNTAR TAMBIÉN SI ES OW-COA) (PREGUNTAR SI ¿IND-CPA IMPLICA NM-CPA?, Y ¿NM-CPA IMPLICA IND-CPA?, ¿ES LO MISMO IND-CCA y NM-CCA?) 26

## Diapositiva 27

- Ahora que ya sabemos que para definir que un cifrado es seguro primero hay que definir contra que es seguro, ahora la siguiente pregunta es ¿cuánto de seguro?
- Como ya hemos hablado, siempre que  , teóricamente cualquier algoritmo se podría romper por fuerza bruta. Obviamente teóricamente no siempre significa que es posible en la práctica, aquí es donde entra el concepto de seguridad computacional.
- Desde el punto de vista de la seguridad computacional, un cifrado ε, es seguro si aún dado un plazo de tiempo razonable con recursos de energía y hardware razonable, el cifrado ε es casi imposible de romper. Por ejemplo si el cifrado ε y tiene un de  teóricamente podrías probar todas las posibles , tal que dados y  , se cumpla que  , pero en la práctica aun probando 100 billones de claves por segundo, se tardaría de media más de 100.000.000.000.000.000.000 años en dar con la clave correcta. Por lo que se podría afirmar que el cifrado es computacionalmente seguro porque es prácticamente imposible de romper, a esto se le conoce como seguridad computacional.
**Seguridad Computacional:**
**27**
**27**
**27**
**27**
**27**
**27**

> 🗒️ **Notas:** 27

## Diapositiva 28

**03 Aleatoriedad criptográfica**
**28**

## Diapositiva 29

- La aleatoriedad está por todas partes en una arquitectura criptográfica y son los cimientos de la seguridad de esta. Sin la aleatoriedad la criptografía sería imposible porque todas las operaciones serían predecibles, y por ello inseguras ¿De qué sirve tener los algoritmos criptográficos más seguros que han existido si las claves que se van a utilizar son predecibles?
- Seguramente muchas veces hayáis escuchado la frase “bits aleatorios”, o “clave aleatoria”, pues sinceramente, no existen los “bits aleatorios”, lo que es aleatorio es el proceso mediante el cual se generan esos bits. Por lo que cuando decimos “bits aleatorios”, a lo que nos referimos realmente es a bits generados mediante un proceso aleatorio.
- ¿Es el string binario 11001011 más aleatorio que el string 00000000?, aunque los dos strings tienen la misma probabilidad de ser generados en un proceso aleatorio, el valor 11001011 parece más aleatorio que el string 00000000, esto sucede porque en el string 00000000 vemos un patrón claro, y en el string 11001011 no vemos ningún patrón claro. Esto nos lleva a dos errores muy comunes a la hora de identificar si algo es aleatorio o no:
- Confundir algo no aleatorio con algo aleatorio: pensar que un string binario como 11001011 es aleatorio simplemente porque “parece aleatorio”.
- Confundir algo aleatorio con algo no aleatorio: Pensar que algo que ha sucedido simplemente por casualidad, ha sucedido por algo más que casualidad. Así como curiosidad este error ha llevado a la humanidad a inventarse la mayoría de las pseudociencias y sistemas de creencias. Es un error tan común que tiene una palabra propia para este suceso: “apofenia”.
**Aleatoriedad criptográfica**
**29**
**29**
**29**
**29**
**29**
**29**

> 🗒️ **Notas:** 29

## Diapositiva 30

- Cualquier proceso aleatorio está caracterizado por una distribución de probabilidad que ofrece toda la información necesaria sobre el carácter aleatorio de un proceso.
- Una distribución de probabilidad debe incluir todos los sucesos posibles de tal manera que la suma de las probabilidades de esos sucesos sea 1. Por ejemplo, si hay  posibles eventos, hay probabilidades  tal que
- Por ejemplo, en el caso de lanzar una moneda al aire, las posibilidades son
- Una distribución uniforme ocurre cuándo todos los sucesos en la distribución tienen la misma probabilidad de suceder, tal que, si hay eventos, entonces cada evento tiene la probabilidad   . En una arquitectura criptográfica, cuándo se genera una clave de 128 bits de forma uniformemente aleatoria, entonces cada una de las claves posibles deberían de tener la probabilidad  de ser generadas esto hace que la generación de una clave sea impredecible y por tanto segura. En contraste si ciertos subgrupos de claves son más probables de ser generados de otros, los ataques de fuerza bruta a él cifrado se facilitan porque un adversario probaría primero las claves más probables de ser generadas.
**Aleatoriedad como una distribución uniforme:**
**30**
**30**
**30**
**30**
**30**
**30**

> 🗒️ **Notas:** 30

## Diapositiva 31

- La entropía es la medida de incertidumbre o desorden en un sistema, cuánto mayor es la entropía, menos es la certeza en el resultado de un proceso aleatorio. Esto significa que más entropía es igual a más impredecibilidad.
- Podemos calcular la entropía de una distribución de probabilidades con la fórmula:
- El logaritmo binario expresa la información en bits y da como resultado valores enteros cuándo las probabilidades son potencias de dos.
- Por ejemplo,  ,   , y de forma general  . Si tomamos claves de 128 bits de una distribución uniforme tal que  y , tendríamos la siguiente entropía:
- Si sustituyéramos 128 con cualquier entero , la entropía de un - string distribuido uniformemente, será n.
**Entropía:**
**31**
**31**
**31**
**31**
**31**
**31**

> 🗒️ **Notas:** (PREGUNTAR AQUÍ CUÁNTO SERÍA LA ENTROPÍA DE UNA MONEDA) 31

## Diapositiva 32

- La lógica detrás de esto sin poner una demostración matemática es que la entropía es maximizada cuándo la distribución es uniforme porque no hay un resultado que sea más posible que ningún otro resultado. Por ello strings de bits no pueden tener más de de entropía.
- La entropía de lanzar una moneda sería la siguiente:
- En caso de que la moneda este trucada, y una cara tenga  de probabilidad, y otra  la entropía sería:
- Como podemos observar, la entropía ha bajado al ser un suceso más probable que otro, por lo cual el resultado sería más predecible, esto es lo que no nos interesa en criptografía.
**Entropía:**
**32**
**32**
**32**
**32**
**32**
**32**

> 🗒️ **Notas:** (PREGUNTAR AQUÍ CUÁNTO SERÍA LA ENTROPÍA DE UNA MONEDA) 32

## Diapositiva 33

**TRNG:**
- Un algoritmo que se ejecuta en un procesador no puede generar nunca entropía ya que un procesador es completamente determinista. Por ello un TRNG utiliza una fuente de entropía procedente del entorno, el cuál es analógico, caótico incierto y por lo tanto impredecible. Esta entropía procede de fenómenos físicos como mediciones de temperatura, ruido acústico, fenómenos eléctricos, etc. Desafortunadamente estas fuentes de entropía analógicas no siempre son fiables y su entropía es muy difícil de estimar (debido a que para estimar la entropía necesitamos conocer  ,pero en fenómenos analógicos nunca se conoce la distribución exacta, y el número de muestras es finita).
- Algunos TRNGs de software recogen la entropía en un sistema operativo de sensores adjuntos, dispositivos de in/out, actividad de red, actividad de discos, logs del sistema, procesos en ejecución, actividades de usuario como presionar teclado, etc. Lo malo es que estas fuentes de entropía pueden ser frágiles y manipuladas por un adversario, adicionalmente son bastante lentas a la hora de dar bits aleatorios.
- Cualquier arquitectura criptográfica necesita bits aleatorios para ser segura, y por ello necesita un componente del que coger estos bits aleatorios, aquí es donde entran en juego los generadores de números aleatorios, para generar números aleatorios necesitas dos cosas:
- True Random Number Generators (TRNGs) and Deterministic Random Number Generators (DRBGs):
**33**
**33**
**33**
**33**
**33**
**33**

> 🗒️ **Notas:** (PREGUNTAR AQUÍ CUÁNTO SERÍA LA ENTROPÍA DE UNA MONEDA) 33

## Diapositiva 34

**DRBG:**
- Los DRBGs dependen de los TRNGs, pero tienen un propósito diferente. Mientras un TRNG produce bits verdaderamente aleatorios de fenómenos analógicos de forma lenta sin ninguna garantía de que esté siendo producidos a partir de una distribución uniforme con alta entropía, los DRBGs producen bits pseudoaleatorios de forma eficiente a partir de fuentes digitales de forma determinista, distribuidos de forma uniforme, y con una entropía suficientemente alta como para garantizar que su uso es seguro en arquitecturas criptográficas. Esencialmente un DRBG transforma unos pocos bits aleatorios poco fiables en un largo string de bits pseudoaleatorios usables en arquitecturas criptográficas.
- Cualquier arquitectura criptográfica necesita bits aleatorios para ser segura, y por ello necesita un componente del que coger estos bits aleatorios, aquí es donde entran en juego los generadores de números aleatorios, para generar números aleatorios necesitas dos cosas:
- True Random Number Generators (TRNGs) and Deterministic Random Number Generators (DRBGs):
**34**
**34**
**34**
**34**
**34**
**34**

> 🗒️ **Notas:** (PREGUNTAR AQUÍ CUÁNTO SERÍA LA ENTROPÍA DE UNA MONEDA) 34

## Diapositiva 35

**04 PRFs y PRPs**
**35**

## Diapositiva 36

- Las PRFs (Pseudorandom Functions) y las PRPs (Pseudorandom Permutations) son la base conceptual de casi toda la criptografía simétrica moderna, en el sentido de que la mayoría de las primitivas simétricas se construyen a partir de ellas o son equivalentes a ellas bajo ciertas condiciones.
- Esto significa que, si tienes una PRF o una PRP segura, puedes construir casi cualquier otra primitiva simétrica a partir de ellas.
- Una PRF es una función cuya salida no es aleatoria, pero es indistinguible de una salida de una función que ha sido escogida de forma verdaderamente aleatoria.
**PRFs y PRPs**
**36**
**36**
**36**
**36**
**36**
**36**

> 🗒️ **Notas:** 36

## Diapositiva 37

**PRFs:**
- Una PRF es una función: , tal que existe un algoritmo “eficiente” determinista que evalúa:
- esto significa que elegir es equivalente a elegir una función que mapea a Y.
- En criptografía utilizamos PRFs seguras para construir la mayoría del resto de primitivas simétricas, pero ¿qué es una PRF segura? Para poder contestar a esta pregunta tendremos que recurrir a la teoría de juegos:
- Para definimos como:
- Sea una PRF:
- (Función F definida por )
- (Set de todas las funciones existentes de X a Y)
- El adversario responde  si cree que el retador está usando una PRF, y  si cree que está usando una función elegida de forma aleatoria
- es una PRF segura si para “eff”
**PRFs y PRPs**
**37**
**37**
**37**
**37**
**37**
**37**

> 🗒️ **Notas:** 37

## Diapositiva 38

**PRFs:**
- es “insignificante”.
- Definido coloquialmente, esto significa que una PRF es segura si un adversario “ppt” eficiente no es capaz de distinguir una PRF de una función verdaderamente aleatoria.
**PRFs y PRPs**
**38**
**38**
**38**
**38**
**38**
**38**

> 🗒️ **Notas:** 38

## Diapositiva 39

**Sea   una PRF segura dónde , ¿son seguras las siguientes construcciones?:**
**Ejercicios**
**39**
**39**
**39**
**39**
**39**
**39**

> 🗒️ **Notas:** 39

## Diapositiva 40

**PRPs:**
- Una PRP (Pseudo Random Permutation) es una función que actúa como permutación tal que dónde:
- Existe un algoritmo “eficiente” determinista que evalúa
- La función  es biyectiva
- Existe un algoritmo “eficiente” determinista que evalúa
- Toda PRP es siempre una PRF, pero no toda PRF es una PRP, por lo que se podría decir que ,lo que diferencia una PRP de una PRF es que el espacio de entrada es el mismo que el espacio de salida, y adicionalmente es biyectiva y reversible si conoces k. Su seguridad se define formalmente como:
- Para  definimos como:
- Sea  una PRP:
- (Permutación  definida por )
- (Set de todas las permutaciones existentes en )
- El adversario responde  si cree que el retador está usando una PRP, y  si cree que está usando una permutación elegida de forma aleatoria
- es una PRP segura si para “eff” ppt :
**PRFs y PRPs**
**40**
**40**
**40**
**40**
**40**
**40**

> 🗒️ **Notas:** 40

## Diapositiva 41

**PRPs**
- es “insignificante”
- Al igual que intuitivamente una PRF es segura si un adversario eficiente no es capaz de distinguir la salida de una PRF de la salida de una función real, diremos que una PRP es segura si un adversario eficiente no es capaz de distinguir la salida de una PRP de la salida de una permutación verdaderamente aleatoria.
- Nota: es importante remarcar que como el espacio de entrada es exactamente igual que el espacio de salida, y una permutación siempre es biyectiva, esto significará que en una PRP nunca hay colisiones, significando esto que dos entradas nunca pueden dar la misma salida
**PRFs y PRPs**
**41**
**41**
**41**
**41**
**41**
**41**

> 🗒️ **Notas:** 41

## Diapositiva 42

**Sea  una PRP segura dónde , ¿son PRPs seguras las siguientes construcciones?:**
**Ejercicios**
**42**
**42**
**42**
**42**
**42**
**42**

> 🗒️ **Notas:** 42

## Diapositiva 43

**Lema de conmutación de PRP:**
**PRFs y PRPs**
**43**
**43**
**43**
**43**
**43**
**43**
**Ejercicio: Sea  y  , definimos una PRP como**
- ¿Es esta una PRP segura?

> 🗒️ **Notas:** 43

## Diapositiva 44

**Lema de conmutación de PRP:**
**PRFs y PRPs**
**44**
**44**
**44**
**44**
**44**
**44**
- Primero vemos el set de funciones invertibles existentes en este conjunto, es trivial ver que solo hay 2:
- Por lo que si elegimos de forma aleatoria  , será equivalente a elegir entre una de las dos funciones invertibles que actúan como permutación en ese espacio.
- Por lo que podemos decir que sí es una PRP segura ya que, si un atacante desconoce k, será incapaz de diferenciar esta PRP de una permutación escogida de forma verdaderamente aleatoria.

> 🗒️ **Notas:** 44

## Diapositiva 45

**Lema de conmutación de PRP:**
**PRFs y PRPs**
**45**
**45**
**45**
**45**
**45**
**45**
**¿Es 𝐸(𝑘, x) una PRF segura?**

> 🗒️ **Notas:** 45

## Diapositiva 46

**Lema de conmutación de PRP:**
**PRFs y PRPs**
**46**
**46**
**46**
**46**
**46**
**46**
**Si observamos el número de funciones posibles, podemos ver que hay 4 funciones:**

> 🗒️ **Notas:** 46

## Diapositiva 47

**Lema de conmutación de PRP:**
**PRFs y PRPs**
**47**
**47**
**El ataque sería tan simple como:**
- El adversario consulta al oráculo en  y en
- Si  decimos que es una PRF , si no, decimos que es una función escogida de forma aleatoria
- La ventaja del adversario sería:
- Lo cual está muy lejos de ser insignificante.
- Definición Lema de PRP switching: Dictamina que cualquier PRP segura es también una PRF segura si  es lo bastante grande.
- Lema: Sea  una PRP definida sobre  , entonces para cualquier adversario  que haga un total de  consultas a el oráculo de PRP:
- Esta propiedad la aprovecharemos cuándo en una construcción necesitemos una PRF segura, y podremos utilizar para ello una PRP segura si  es lo bastante grande.
**47**
**47**
**47**
**47**
**47**
**47**

> 🗒️ **Notas:** 47

