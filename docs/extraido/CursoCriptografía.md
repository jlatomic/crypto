# CursoCriptografía

Curso de criptografía:

Introducción del curso

El objetivo de este curso es dotar al alumnado de las competencias esenciales en criptografía aplicada para abordar adecuadamente el desarrollo de proyectos que requieren el uso de técnicas, algoritmos y prácticas criptográficas.

La criptografía es una herramienta indispensable que se utiliza para proteger la información en los sistemas informáticos. Se utiliza en todas partes y la emplean a diario miles de millones de personas en todo el mundo. Se utiliza para proteger los datos en reposo y los datos en tránsito. Los sistemas criptográficos forman parte integral de los protocolos estándar, sobre todo del protocolo Transport Layer Security (TLS), lo que facilita relativamente la incorporación de un cifrado robusto en una amplia gama de aplicaciones. Aunque es extremadamente útil, la criptografía también es muy frágil. El sistema criptográfico más seguro puede fallar espectacularmente por un solo error de especificación o de programación. Ninguna cantidad de pruebas unitarias revelará una vulnerabilidad de seguridad en un sistema criptográfico. En cambio, para argumentar que un sistema criptográfico es seguro, nos basamos en modelos matemáticos y demostraciones que muestren que un sistema concreto cumple las propiedades de seguridad que se le atribuyen. A menudo necesitamos introducir ciertas suposiciones plausibles para que nuestros argumentos de seguridad sean válidos.

En este curso veremos que es la criptografía, que propiedades de seguridad nos brinda, que tipos de algoritmos se utilizan para según que funcionalidades, y como los protocolos criptográficos más seguros pueden ser rotos de forma trivial ante el más mínimo error de implementación.

Quotes que me gustan sobre criptografía:

“There are two types of cryptography: one that will prevent your little sister from reading your files, and one that will prevent major governments from reading them.”

“Cryptography is typically bypassed, not penetrated.”

“Cryptography succeeds where major government organizations have failed: keeping a secret secret.”

“Companies and governments want you to be secure, but not against them.”

Historia de la criptografía

La criptografía nació cuándo alguien tenía un secreto y otro alguien quería escucharlo. Los egipcios y griegos ya escondían mensajes con trucos y símbolos, algunos eran tan creativos que hoy diríamos “esto no es seguridad, es decoración con intención”.

Los espartanos usaban la scytale, enrollaban una tira de cuero en un palo para descifrar un mensaje, si el palo no era muy preciso, a veces quedaba una frase tipo: “RXUNION MQÑANO”, y les tocaba adivinar el significado con fé e intuición.

Después un tal Julio Cesar inventó el “cifrado de ejemplo para principiantes”, para ello desplazaba las letras de un alfabeto un número fijo de veces (cifrado monoalfabético). Este cifrado fue un éxito y mantuvo información crítica secreta durante siglos, hasta que alguien que sabía leer y contar (un set de conocimientos muy poco común en la época) se dio cuenta que contar letras no es tan difícil.

En la edad media los árabes inventan el análisis de frecuencias, básicamente alguien pensó: “si una letra sale mucho, probablemente sea una vocal o consonante muy usada”, fue como describir que el secreto de muchas cartas cifradas era simplemente estadística y ver que carácter aparece más.

En el siglo XV, Giovan Battista Belasso vio el cifrado de César y decidió mejorarlo substancialmente, para ello decidió que en vez de desplazar todas las letras del mensaje un número fijo de veces, ahora cada letra se desplazaría un número variable de veces en función de una clave (cifrado polialfabético) esta mejora substancial sobre el cifrado de Cesar que entonces ya tenía 1500 años de antigüedad logró multiplicar la complejidad del cifrado sin perder sencillez. Este cifrado fue irrompible durante siglos y se vendió como “el cifrado indescifrable” hasta que dejó de serlo en el siglo XIX. Posdata: este cifrado se ha conocido toda la vida como cifrado de Vinegère al ser publicado inicialmente por Blaise de Vinegère

En el siglo XX se produjo el máximo crecimiento en el ámbito criptográfico hasta la fecha gracias a la segunda guerra mundial. Entra en escena la máquina Enigma: engranajes, rotores y un aire de “esto no lo rompe nadie”. Entonces llega un equipo de criptógrafos matemáticos con Alan Turing como figura clave y logran romperla creando uno de los primeros ordenadores programables de la historia (Sí, el padre de la informática antes que informático fue criptógrafo). Lo importante aquí es que la criptografía deja de ser “manual con lápiz” a ser algo industrial, con esto la información se convierte en un campo de batalla.

Poco a poco, la criptografía fue desapareciendo del ámbito público para quedar relegada al interior de organizaciones gubernamentales dedicadas a la inteligencia y contrainteligencia. Entre ellas, la más relevante fue la Agencia de Seguridad Nacional (NSA) de los Estados Unidos. Desde comienzos de la década de 1950 hasta mediados de la de 1970, la NSA monopolizó y bloqueó por completo la publicación de cualquier avance en el campo de la criptografía. Este control se logró con éxito mediante la implantación de un riguroso plan de censura del conocimiento criptográfico (considerado entonces como equiparable a un armamento gubernamental), así como a través de una elevada remuneración de sus empleados, estrategia que resultó altamente eficaz y evidenció que unas condiciones laborales adecuadas reducen significativamente el riesgo de filtración de información.

Finalmente, a partir de mediados de la década de 1970, la NSA comenzó a publicar “estándares de cifrado” destinados a su utilización por la población civil. La filosofía subyacente a dichos estándares ha sido siempre la misma: el cifrado debía ser lo suficientemente robusto como para permitir a un civil proteger su información frente a otros civiles, pero no tan seguro como para impedir el acceso a dicha información por parte de las agencias gubernamentales. De este modo surgieron diversos estándares públicos, como el DES (Data Encryption Standard).

La filosofía de “solo yo puedo romperlo, por lo tanto, es seguro” perdió relevancia entre las agencias de seguridad de los países más influyentes cuando advirtieron que otras agencias de seguridad podían vulnerar los algoritmos utilizados por los ciudadanos y obtener ventajas estratégicas. En consecuencia, se adoptó la filosofía de “algoritmo seguro que nadie puede romper”, lo que incrementó de forma notable la seguridad de los algoritmos públicos. Gracias a ello, las agencias de inteligencia extranjeras dejaron de poder leer los textos cifrados de los ciudadanos de un país; sin embargo, las agencias gubernamentales del propio país podían seguir accediendo a dichos textos cifrados mediante la instalación de backdoors secretos en las implementaciones criptográficas.

Con el avance de las comunicaciones y la digitalización progresiva de la vida cotidiana, la criptografía pasó de ser una herramienta de nicho reservada a diplomáticos, militares y personas que escribían cartas como si fueran guiones de espionaje a convertirse en un instrumento potencialmente universal. Y, como suele ocurrir cuando una tecnología permite a la ciudadanía hacer algo sin pedir permiso, la reacción institucional fue, en no pocas ocasiones, una mezcla de prudencia, ansiedad y vocación normativa. En términos estrictamente formales, los gobiernos han justificado históricamente sus esfuerzos de control del cifrado invocando objetivos legítimos: seguridad nacional, prevención del delito, persecución del terrorismo, y una lista de propósitos tan impecables que casi dan ganas de aplaudir con moderación.

Actualmente vivimos un momento de oro en la investigación criptográfica, la amenaza no inminente del ordenador post-cuántico, que supondría la consecuente ruptura de varios algoritmos públicos, ha permitido que aumente enormemente la inversión en investigación criptográfica de algoritmos post-cuánticos.

¿Qué es un cifrado?

Un cifrado ε, está definido matemáticamente sobre   siendo  todo el conjunto de claves posibles,  todo el conjunto de plaintexts posibles (texto en claro), y  todo el conjunto de ciphertexts posibles (textos cifrados). está compuesto por un par de algoritmos eficientes  tal que:

Como podemos suponer, los cifrados antiguos estaban limitados a las operaciones que podías hacer con un papel y un lápiz, por ello debían ser simples, y su seguridad estaba limitada a las operaciones que se podían hacer de forma viable con papel y lápiz (mayoritariamente substituciones polialfabéticas). En los cifrados de Cesar y Vigenère, la substitución era una rotación en el alfabeto cifrado.

La substitución de un cifrado seguro, no puede ser cualquier substitución, debe de ser una permutación, por ejemplo, una substitución que transforma las letras A, B, C, D en D, B, A, C es una permutación, pero una que transforma A, B, C, D en B, D, A, A no es una permutación porque C y D se mapean en A. Adicionalmente no nos vale cualquier permutación. Necesitamos que sea una permutación segura. Para ello debe de satisfacer:

La permutación usada debe de ser determinada por la clave

Diferentes claves deben de dar diferentes permutaciones

La permutación debe de parecer “aleatoria” (profundizaremos más en esto próximamente)

Para saber relativizar la seguridad de un cifrado, tenemos que saber que se considera un cifrado perfecto. Un cifrado perfecto provee de la noción de seguridad de perfect secrecy, lo cual significa que aún si un adversario tiene capacidad de computación ilimitada, no puede aprender nada del plaintext a partir del ciphertext excepto su longitud.

El cifrado perfecto más famoso es el one time pad. Su funcionamiento es trivial:

Tomamos una clave dónde  , y ciframos tal que:

dónde el signo significa el XOR lógico bit a bit, definido como: (poner tabla de verdad en diapos)

Para descifrar el ciphertext, es tan trivial como:  .Podemos verificar que esto es cierto porque , y siempre será 0.

¿Porque el one time pad ofrece el secreto perfecto?

El motivo es tan simple como que en cualquier cifrado perfecto, se cumple que:

Sea ε  un cifrado de Shannon definido sobre  , consideramos un experimento probabilístico dónde la variable aleatoria  está distribuida uniformemente sobre el espacio de clave , si para todo  y todo se cumple que:

Entonces decimos que ε es un cifrado perfecto (o cifrado de Shannon). Explicado de forma más sencilla, sabemos que el XOR bit a bit de una variable uniformemente aleatoria definida sobre  con una variable fija no aleatoria definida sobre  da de resultado una variable  distribuida uniformemente sobre  , Por lo que en el caso del cifrado perfecto dónde  , saber  no da ninguna información sobre  más allá de su longitud en bits.

Por el ejemplo, si tiene 128 bits, eso significa que tiene 128 bits también. Por lo que hay  posibles para un , con lo que el atacante no tendría ninguna información de  a partir de solo . Esto No se cumpliría para un cifrado no perfecto dónde por ejemplo las claves tienen 64 bits y por ello hay  claves posibles, ya que podemos descartar  posibles dado , ya que solo hay  posibles claves.

(Preguntar si quieren la demostración del xor)

Si el one time pad es el cifrado más seguro que existe, el cifrado menos seguro que existe es uno que

PREGUNTAR PORQUE SI EL ONE TIME PAD ES PERFECTO, NO SE USA SIMPLEMENTE EL ONE TIME PAD SIEMPRE PARA SECURIZAR LAS COMUNICACIONES.

Ejercicio: Sea

Definimos el siguiente cifrado sobre :

¿Tiene este cifrado la noción de seguridad de perfect secrecy suponiendo que la clave  se escoge de forma uniformemente aleatoria?

Solución:

Siempre que la clave  se elija de forma uniformemente aleatoria y se use solo una vez, el esquema sí tiene perfect secrecy. Ya que:

Dado un mensaje fijo  y un criptograma fijo

Para ese par, existe una única clave

Como hemos escogido  de forma aleatoria, tenemos que:

Por lo que:

Eso significa, que el resultado no depende de , ya que hay exactamente una clave que mapea un mensaje a todos los ciphertexts dentro de  .

Seguridad criptográfica

Ahora que sabemos que los cifrados clásicos son inseguros, y que los cifrados con perfect secrecy no son usables en el mundo real, tendremos que sacrificar un poco de la seguridad si queremos cifrados seguros y usables. Pero ¿Que significa que un cifrado es seguro?

De forma obvia pero informal, se diría: “que un adversario no pueda descifrar los mensajes”.

Una forma más formal de describir un cifrado seguro sería: “Un cifrado es seguro aún si dado un gran número de pares de plaintext-ciphertext, no se puede aprender nada del comportamiento del cifrado cuando se aplique a otros plaintexts o ciphertexts”. Esto da pie a las siguientes cuestiones:

¿Como consigue el atacante el número de pares plaintext-ciphertext?, esto vendrá definido por lo que llamamos attack models o modelos de ataque. Estos describen que puede y que no puede hacer un adversario.

¿Qué se puede “aprender” del cifrado, y cuál es el “comportamiento del cifrado”?  Esto está definido en las security goals o metas de seguridad. Estas describen que se considera un ataque exitoso.

Los modelos de ataque siempre van acompañados de metas de seguridad, como en toda arquitectura de seguridad, no se puede afirmar que algo sea seguro sin explicar contra quién, o de que está protegido. Una noción de seguridad o security notion es la combinación de un modelo de ataque con una meta de seguridad. Afirmaremos que un cifrado cumple con una noción de seguridad si un atacante atacando de acuerdo a un modelo de ataque, no puede conseguir romper la meta de seguridad con una probabilidad significante.

Modelos de ataque:

Los objetivos de los modelos de ataque son:

Establecer requisitos para los criptógrafos que diseñan algoritmos criptográficos para que entiendan contra que ataques se tienen que proteger.

Dar directrices a diseñadores de criptografía aplicada sobre si es seguro o no usar un cifrado en un entorno concreto.

Dar pistas a los criptoanalistas sobre si un ataque es o no es válido (Un ataque sólo es válido si es viable en el modelo de ataque considerado)

Los modelos de ataque no tienen por qué representar la realidad con exactitud, lo importante es que no subestimen las capacidades de un atacante, sobrestimar las capacidades de un atacante es algo bueno, hacedme caso que solo los criptógrafos paranoicos sobreviven en este mundo.

El Principio de Kerckhoff o como a mí me gusta llamarlo “el principio más ignorado del mundo por las agencias de seguridad gubernamentales”, demuestra que la seguridad de un cifrado debe recaer SOLO en que la clave sea secreta, y no en que el diseño del cifrado sea secreto. Esto evita la falsa sensación de seguridad que proporciona que un cifrado sea irrompible porque “no se conoce su diseño”. Algo parecido es si en la vida real te aseguran que este paraguas te para la lluvia solo si no llueve.

Dicho esto, todos los modelos de ataque que usaremos en este curso van a seguir el principio de Kerckhoff.

Modelos de caja negra:

En los modelos de caja negra el cifrado actúa como una caja mágica dónde dentro hay un gnomo que realiza operaciones, y nosotros desconocemos que operaciones está haciendo, se diferencias dos ramas principales, ataques pasivos dónde solo podemos ver lo que sale de la caja negra, y ataques activos dónde además podemos interactuar con la caja negra.

Hay innumerables modelos de caja negra, aquí listaré algunos de los más importantes del más débil a el más fuerte:

Ciphertext-only attack (COA): El adversario solo pueden observar los ciphertexts que salen de la caja negra, modelo de ataque pasivo.

Known-plaintext attack (KPA): El adversario pueden observar los textos cifrados que salen de la caja negra, y sus plaintexts asociados, también es un modelo de ataque pasivo.

Choosen-plaintext attack (CPA): El adversario puede realizar peticiones de cifra de plaintexts de su elección, y observar los ciphertexts resultantes. Modelo de ataque activo.

Choosen-ciphertext attack (CCA): El adversario puede realizar peticiones de cifra de plaintext, y descifrado de plaintext y observar sus resultados. Modelo de ataque activo.

Modelos de caja gris:

En los modelos de caja gris, el adversario tiene acceso a la implementación del cifrado. Esto hace que los modelos de caja gris sean más realistas que los modelos de caja negra para aplicaciones como tarjetas inteligentes, sistemas integrados y sistemas virtualizados, a los que los atacantes suelen tener acceso físico y, por lo tanto, pueden manipular el funcionamiento interno de los algoritmos. Los modelos de caja gris son mucho más dificil de modelar con precisión que los modelos de caja negra porque dependen de propiedades físicas analógicas en vez de los inputs y outputs de un algoritmo. Y la historia de la criptografía a menudo nos ha demostrado que la teoría criptográfica no suele plasmar correctamente la complejidad del mundo real. Se dividen en dos grupos:

Ataques no invasivos o de canal lateral: Los ataques de canal lateral observan y miden características analógicas que fugan datos críticos de un cifrado sin alterar su integridad. En el caso de las implementaciones puramente de software, los canales laterales típicos son el tiempo de ejecución y el comportamiento del sistema que rodea al cifrado, como los mensajes de error, los valores de retorno y las ramificaciones. En el caso de las implementaciones en tarjetas inteligentes, por ejemplo, los atacantes que utilizan canales laterales miden el consumo de energía, las emanaciones electromagnéticas (tempest) o el ruido acústico.

Ataques invasivos: Los ataques invasivos son una clase de ataques contra implementaciones de cifrado que son más potentes que los ataques de canal lateral y resultan más costosos, ya que a menudo requieren equipos sofisticados. Se pueden llevar a cabo ataques básicos de canal lateral con un ordenador estándar y un osciloscopio comercial, pero los ataques invasivos pueden requerir herramientas como un microscopio de alta resolución y un laboratorio químico. Los ataques invasivos consisten en todo un conjunto de técnicas y procedimientos, entre los que se incluyen el uso de ácido nítrico para retirar el encapsulado de un chip, la obtención de imágenes microscópicas, la ingeniería inversa parcial y la modificación del comportamiento del chip mediante técnicas como la inyección de fallos por láser y las inyecciones electromagnéticas (fault injection).

Metas de seguridad:

One wayness (OW): significa que el proceso de cifrar un mensaje es fácil, pero el proceso inverso, descifrarlo sin la clave correcta, es prácticamente imposible desde el punto de vista computacional.

Indistinguishability (IND): Los textos cifrados de un cifrado que cumple esta propiedad deben de ser indistinguibles de strings verdaderamente aleatorios.

Nonmalleability (NM): Dado un texto cifrado , no debería de ser posible crear otro texto cifrado , cuyo plaintext  este relacionado de ninguna manera significativa con

Existential Unforgeability (EUF): aunque un atacante pueda pedir al sistema etiquetas/firmas válidas para mensajes de su elección (es decir, tenga acceso a un “oráculo” de firmado/autenticación), le debe resultar prácticamente imposible fabricar una etiqueta/firma válida para algún mensaje nuevo que no haya consultado antes.

Nociones de seguridad:

Las metas de seguridad solo son útiles cuando son combinadas con un modelo de ataque, tal que por ejemplo un cifrado que cumple OW-COA, significa que el cifrado no debe de ser invertible por un atacante que posea varios ciphertexts, pero no posea su clave.

Ejemplos de nociones de seguridad:

OW-COA (One-Way under Ciphertext-Only Attack):

Idea: la cifra debe ser “difícil de invertir” viendo solo el/los cifrados.

Qué exige: dado un conjunto de mensajes cifrados  (normalmente de un mensaje “aleatorio” o desconocido), un atacante no debería poder recuperar el plaintext asociado a cualquiera de estos ciphertexts con ventaja no despreciable.

Nota: es una noción débil: que no puedas recuperar el mensaje no implica necesariamente que no aprendas “algo” sobre él.

IND-KPA (Indistinguishability under Known-Plaintext Attack)

Idea: aunque el atacante conozca algunos pares  (mensajes y sus cifrados reales), no debe poder distinguir mensajes cifrados nuevos de strings verdaderamente aleatorios.

Qué exige (intuición): el adversario, tras ver esos pares conocidos. Recibirá dos mensajes  , uno es un ciphertext de un plaintext desconocido por el adversario, y otro es un string aleatorio, si el atacante no es capaz de distinguir cuál de los dos mensajes es el ciphertext y cuál es el string aleatorio con probabilidad mayor o menor a ½, decimos que cifrado cumple IND-KPA.

Nota: es una noción más fuerte que OW-COA, pero sigue sin ser suficiente en la mayoría de los casos del mundo real.

(PREGUNTAR A LOS ALUMNOS SI EL TWO TIME PAD ES IND-KPA, PREGUNTAR TAMBIÉN SI ES OW-COA)

NM-CPA (Non-Malleability under Chosen Plaintext Attack)

Idea: el atacante no debe poder manipular un cifrado para producir otro cifrado cuyo descifrado esté relacionado con el original.

Qué exige: incluso con acceso a un oráculo de cifrado (CPA), al recibir un reto , el adversario no puede generar un cifrado diferente  tal que      tenga alguna relación no trivial con      (según una relación que el atacante intenta explotar).

(PREGUNTAR A LOS ALUMNOS SI EL ONE TIME PAD ES NM-CPA, PREGUNTAR SI CUMPLE CUALQUIER NOCION DE NM)

IND-CPA (Indistinguishability under plaintext attack)

Idea: También conocida como seguridad semántica, es la noción de seguridad estándar que se pide a cualquier cifrado hoy en día. Captura la intuición de que los textos cifrados no deben de dar ninguna información sobre los textos en claro.

Qué exige: Ningún adversario debe ser capaz de distinguir con ventaja no despreciable el cifrado de un mensaje de el cifrado de otro mensaje  de la misma longitud, incluso teniendo acceso a un oráculo de cifrado que cifra cualquier mensaje que el adversario elija.

Nota: Como veremos más adelante, para conseguir esta noción de seguridad es necesario que al cifrar dos veces el mismo mensaje nos de dos ciphertext diferentes, esto se conoce como randomized encryption.

(PREGUNTAR SI ¿IND-CPA IMPLICA NM-CPA?, Y ¿NM-CPA IMPLICA IND-CPA?, ¿ES LO MISMO IND-CCA y NM-CCA?)

Seguridad Computacional:

Ahora que ya sabemos que para definir que un cifrado es seguro primero hay que definir contra que es seguro, ahora la siguiente pregunta es ¿cuánto de seguro?

Como ya hemos hablado, siempre que  , teóricamente cualquier algoritmo se podría romper por fuerza bruta. Obviamente teóricamente no siempre significa que es posible en la práctica, aquí es donde entra el concepto de seguridad computacional.

Desde el punto de vista de la seguridad computacional, un cifrado ε, es seguro si aún dado un plazo de tiempo razonable con recursos de energía y hardware razonable, el cifrado ε es casi imposible de romper. Por ejemplo si el cifrado ε y tiene un de teóricamente podrías probar todas las posibles , tal que dados y  , se cumpla que  , pero en la práctica aun probando 100 billones de claves por segundo, se tardaría de media más de 100.000.000.000.000.000.000 años en dar con la clave correcta. Por lo que se podría afirmar que el cifrado es computacionalmente seguro porque es prácticamente imposible de romper.

Aleatoriedad criptográfica

La aleatoriedad está por todas partes en una arquitectura criptográfica y son los cimientos de la seguridad de esta. Sin la aleatoriedad la criptografía sería imposible porque todas las operaciones serían predecibles, y por ello inseguras ¿De qué sirve tener los algoritmos criptográficos más seguros que han existido si las claves que se van a utilizar son predecibles?

Seguramente muchas veces hayáis escuchado la frase “bits aleatorios”, o “clave aleatoria”, pues sinceramente, no existen los “bits aleatorios”, lo que es aleatorio es el proceso mediante el cual se generan esos bits. Por lo que cuando decimos “bits aleatorios”, a lo que nos referimos realmente es a bits generados mediante un proceso aleatorio.

¿Es el string binario 11001011 más aleatorio que el string 00000000?, aunque los dos strings tienen la misma probabilidad de ser generados en un proceso aleatorio, el valor 11001011 parece más aleatorio que el string 00000000, esto sucede porque en el string 00000000 vemos un patrón claro, y en el string 11001011 no vemos ningún patrón claro. Esto nos lleva a dos errores muy comunes a la hora de identificar si algo es aleatorio o no:

Confundir algo no aleatorio con algo aleatorio: pensar que un string binario como 11001011 es aleatorio simplemente porque “parece aleatorio”.

Confundir algo aleatorio con algo no aleatorio: Pensar que algo que ha sucedido simplemente por casualidad, ha sucedido por algo más que casualidad. Así como curiosidad este error ha llevado a la humanidad a inventarse la mayoría de las pseudociencias y sistemas de creencias. Es un error tan común que tiene una palabra propia para este suceso: “apofenia”.

Aleatoriedad como una distribución uniforme:

Cualquier proceso aleatorio está caracterizado por una distribución de probabilidad que ofrece toda la información necesaria sobre el carácter aleatorio de un proceso.

Una distribución de probabilidad debe incluir todos los sucesos posibles de tal manera que la suma de las probabilidades de esos sucesos sea 1. Por ejemplo, si hay  posibles eventos, hay probabilidades  tal que Por ejemplo en el caso de lanzar una moneda al aire, las posibilidades son Una distribución uniforme ocurre cuándo todos los sucesos en la distribución tienen la misma probabilidad de suceder, tal que, si hay      eventos, entonces cada evento tiene la probabilidad      . En una arquitectura criptográfica, cuándo se genera una clave de 128 bits de forma uniformemente aleatoria, entonces cada una de las         claves posibles deberían de tener la probabilidad           de ser generadas esto hacer que la generación de una clave sea impredecible y por tanto segura. En contraste si ciertos subgrupos de claves son más probables de ser generados de otros, los ataques de fuerza bruta a él cifrado se facilitan porque un adversario probaría primero las claves más probables de ser generadas.

Entropía:

La entropía es la medida de incertidumbre o desorden en un sistema, cuánto mayor es la entropía, menos es la certeza en el resultado de un proceso aleatorio. Esto significa que más entropía es igual a más impredecibilidad.

Podemos calcular la entropía de una distribución de probabilidades con la fórmula:

El logaritmo binario expresa la información en bits y da como resultado valores enteros cuándo las probabilidades son potencias de dos. Por ejemplo  ,   , y de forma general  . Si tomamos claves de 128 bits de una distribución uniforme tal que  y , tendríamos la siguiente entropía:

Si sustituyéramos 128 con cualquier entero , la entropía de un - string distribuido uniformemente, será n.

La lógica detrás de esto sin poner una demostración matemática es que la entropía es maximizada cuándo la distribución es uniforme porque no hay un resultado que sea más posible que ningún otro resultado. Por ello strings de bits no pueden tener más de de entropía.

(PREGUNTAR AQUÍ CUÁNTO SERÍA LA ENTROPÍA DE UNA MONEDA)

La entropía de lanzar una moneda sería la siguiente:

(PREGUNTAR QUE PASARÍA SI LA MONEDA ESTA TRUCADA Y UNA CARA TIENE PROBABILIDAD ¼ Y OTRA ¾)

En caso de que la moneda este trucada, y una cara tenga  de probabilidad, y otra  la entropía sería:

Como podemos observar, la entropía ha bajado al ser un suceso más probable que otro, por lo cual el resultado sería más predecible, esto es lo que no nos interesa en criptografía.

True Random Number Generators (TRNGs) and Deterministic Random Number Generators (DRBGs):

Cualquier arquitectura criptográfica necesita bits aleatorios para ser segura, y por ello necesita un componente del que coger estos bits aleatorios, aquí es donde entran en juego los generadores de números aleatorios, para generar números aleatorios necesitas dos cosas:

TRNG: Un algoritmo que se ejecuta en un procesador no puede generar nunca entropía ya que un procesador es completamente determinista. Por ello un TRNG utiliza una fuente de entropía procedente del entorno, el cuál es analógico, caótico incierto y por lo tanto impredecible. Esta entropía procede de fenómenos físicos como mediciones de temperatura, ruido acústico, fenómenos eléctricos, etc. Desafortunadamente estas fuentes de entropía analógicas no siempre son fiables y su entropía es muy difícil de estimar (debido a que para estimar la entropía necesitamos conocer  ,pero en fenómenos analógicos nunca se conoce la distribución exacta, y el número de muestras es finita).

Algunos TRNGs de software recogen la entropía en un sistema operativo de sensores adjuntos, dispositivos de in/out, actividad de red, actividad de discos, logs del sistema, procesos en ejecución, actividades de usuario como presionar teclado, etc. Lo malo es que estas fuentes de entropía pueden ser frágiles y manipuladas por un adversario, adicionalmente son bastante lentas a la hora de dar bits aleatorios.

DRBG: Los DRBGs dependen de los TRNGs, pero tienen un propósito diferente. Mientras un TRNG produce bits verdaderamente aleatorios de fenómenos analógicos de forma lenta sin ninguna garantía de que esté siendo producidos a partir de una distribución uniforme con alta entropía, los DRBGs producen bits pseudoaleatorios de forma eficiente a partir de fuentes digitales de forma determinista, distribuidos de forma uniforme, y con una entropía suficientemente alta como para garantizar que su uso es seguro en arquitecturas criptográficas. Esencialmente un DRBG transforma unos pocos bits aleatorios poco fiables en un largo string de bits pseudoaleatorios usables en arquitecturas criptográficas.,

PRFs y PRPs

Las PRFs (Pseudorandom Functions) y las PRPs (Pseudorandom Permutations) son la base conceptual de casi toda la criptografía simétrica moderna, en el sentido de que la mayoría de las primitivas simétricas se construyen a partir de ellas o son equivalentes a ellas bajo ciertas condiciones.

Esto significa que, si tienes una PRF o una PRP segura, puedes construir casi cualquier otra primitiva simétrica a partir de ellas.

PRFs:

Una PRF es una función: , tal que existe un algoritmo “eficiente” determinista que evalúa: , esto significa que elegir es equivalente a elegir una función que mapea a Y.

En criptografía utilizamos PRFs seguras para construir la mayoría del resto de primitivas simétricas, pero ¿qué es una PRF segura? Para poder contestar a esta pregunta tendremos que recurrir a la teoría de juegos:

Para definimos como:

Sea una PRF:

(Función F definida por )

(Set de todas las funciones existentes de X a Y)

es una PRF segura si para “eff” :

es “insignificante”.

Definido coloquialmente, esto significa que una PRF es segura si un adversario eficiente no es capaz de distinguir una PRF de una función verdaderamente aleatoria.

Ejercicio: Sea   una PRF segura dónde , ¿son seguras las siguientes construcciones?:

SOLUCIONES:

1:

Un adversario puede construir un distinguidor trivial tal que:

Elige cualquier , por ejemplo

Consulta el oráculo, y recibe

Mira el último bit de

Si es 0, responde “es , o “

Si es 1, responde “es una función verdaderamente aleatoria”, o

Resolución:

En el caso de , el adversario acierta con Probabilidad = 1

En el caso de , el adversario acierta con probabilidad = 1/2

El Adversario ganaría con una ventaja:  lo cual es mucho mayor que insignificante, por lo cual la construcción estaría rota trivialmente

2:

Sabemos que  es una PRF segura, y el xor de  es trivialmente invertible porque conocemos el valor de x, por lo que  , y sabemos que  es una PRF segura, por lo que también es una PRF segura.

3:

El adversario construye un distinguidor tal que:

Elige x = y

Consulta el oráculo, y recibe

Comprueba si

Sí , entonces responde “es “, o

Sí , entonces responde “es una función verdaderamente aleatoria” o

Resolución:

En el caso de  , el adversario acierta con Probabilidad = 1

En el caso de , el adversario acierta con probabilidad =

El adversario gana con ventaja , Por ello no es una PRF segura.

¿Y si ponemos de condición para el oráculo que , entonces sería una PRF segura?

4:

El adversario construye un distinguidor eficiente tal que:

Elige, dónde y

Consulta al oráculo los resultados de , , ,

Calcula

Comprueba si

Sí responde “es “, o

Sí                responde “es una función verdaderamente aleatoria” o

Resolución:

En el caso de  , el adversario acierta con Probabilidad = 1

En el caso de , el adversario acierta con probabilidad =

El adversario gana con ventaja:  , por ello  no es una PRF segura

5:

Sabemos que  es indistinguible de una función verdaderamente aleatoria si no conocemos , y en  no conocemos  ni , sabemos también que el xor de dos strings aleatorios, da como resultado otro string aleatorio, por lo que la salida de  es indistinguible de la salida de una función verdaderamente aleatoria por cualquier adversario.

PRPs:

Una PRP (Pseudo Random Permutation) es una función que actúa como permutación tal que dónde:

Existe un algoritmo “eficiente” determinista que evalúa

La función  es biyectiva

Existe un algoritmo “eficiente” determinista que evalúa

Toda PRP es siempre una PRF, pero no toda PRF es una PRP, por lo que se podría decir que ,lo que diferencia una PRP de una PRF es que el espacio de entrada es el mismo que el espacio de salida, y adicionalmente es biyectiva y reversible si conoces k.

Su seguridad se define formalmente como:

Para  definimos como:

Sea  una PRP:

(Permutación  definida por )

(Set de todas las permutaciones existentes en )

es una PRP segura si para “eff” ppt :

es “insignificante”

Al igual que intuitivamente una PRF es segura si un adversario eficiente no es capaz de distinguir la salida de una PRF de la salida de una función real, diremos que una PRP es segura si un adversario eficiente no es capaz de distinguir la salida de una PRP de la salida de una permutación verdaderamente aleatoria.

Nota: es importante remarcar que como el espacio de entrada es exactamente igual que el espacio de salida, y una permutación siempre es biyectiva, esto significará que en una PRP nunca hay colisiones, significando esto que dos entradas nunca pueden dar la misma salida

Ejercicio: Sea  una PRP segura dónde , ¿son PRPs seguras las siguientes construcciones?:

SOLUCIONES:

1:

Un adversario construye un distinguidor eficiente tal que:

Elige varios valores

Consulta a el oráculo los resultados

Comprueba sí en algún caso

Si encuentra algún caso dónde  responde “es “, o

Si no lo encuentra responde “es una permutación verdaderamente aleatoria” o

Resolución:

En el caso de  el adversario acierta con una probabilidad dependiente del número de consultas realizadas (no voy a poner la formula porque da miedo y no es el punto de la explicación)

En el caso de  la probabilidad es siempre 0.

Por lo que la ventaja del adversario cuándo crece el número de consultas deja de ser insignificante y por ello no es una PRP segura. De hecho, ni siquiera es una PRP ya que al ser posible una colisión de valores, ni siquiera es biyectiva.

2:

Si nos fijamos, por cada clave fija ,  es una constante

Por lo que  dónde c es una constante

Sabemos que el xor de una constante con un string es una permutación en  , y la composición de permutaciones es una permutación.

Por ello sí  es indistinguible de una permutación aleatoria, entonces  también lo es.

Por ello podemos decir que  SI es una PRP segura.

3:

Sí  es una permutación pseudoaleatoria segura, y una permutación aleatoria compuesta de sigo misma sigue siendo una permutación aleatoria, entonces  es una PRP segura.

4:

El adversario:

Elije un valor y otro valor

Consulta al oráculo y obtiene  ,

Comprueba si

Sí  devuelve

Sí  devuelve

Resolución:

En el caso de  el adversario acierta con probabilidad = 1

En el caso de  el adversario acierta con probabilidad =

La ventaja del adversario es:

Por lo que esta PRP es completamente insegura.

Lema de conmutación de PRP:

Ejercicio: Sea  y  , definimos una PRP como

¿Es esta una PRP segura? ((HACER PENSAR A LOS ALUMNOS))

Primero vemos el set de funciones invertibles existentes en este conjunto, es trivial ver que solo hay 2:

Por lo que si elegimos de forma aleatoria  , será equivalente a elegir entre una de las dos funciones invertibles que actúan como permutación en ese espacio.

Por lo que podemos decir que sí es una PRP segura ya que, si un atacante desconoce k, será incapaz de diferenciar esta PRP de una permutación verdaderamente aleatoria.

¿Y es una PRF segura? (Hacer pensar a los alumnos)

Si observamos el número de funciones posibles, podemos ver que hay 4 funciones:

El ataque sería tan simple como:

El adversario consulta al oráculo en  y en

Si  decimos que es una PRF ( , en otro caso respondemos que es una función verdaderamente aleatoria . La ventaja del adversario sería:

Lo cual está muy lejos de ser insignificante.

Definición Lema de PRP switching: Dictamina que cualquier PRP segura es también una PRF segura si  es lo bastante grande.

Lema: Sea  una PRP definida sobre  , entonces para cualquier adversario  que haga un total de  consultas a el oráculo de PRP:

Esta propiedad la aprovecharemos cuándo en una construcción necesitemos una PRF segura, y podremos utilizar para ello una PRP segura si  es lo bastante grande.

5. Cifrados de Flujo

Previamente se han introducido la noción de seguridad perfecta o perfect secrecy, y se ha mostrado porque no es usable en el mundo real  , debido a esto necesitamos llegar a un punto intermedio que nos permita cifrar mensajes de longitud arbitraria con claves de tamaños fijos y pequeños, facilitando la gestión de claves mientras el cifrado sigue siendo seguro.

Generadores Pseudoaleatorios (PRGs):

Recordemos el one-time pad mencionado previamente, dónde  , nos gustaría poder utilizarlo para cifrar mensajes pero con claves mucho más pequeñas, así que la idea es usar una “seed” de tamaño  tal que si el tamaño del mensaje es  , y  , podemos “estirar” la seed de manera que produzca un flujo de bits pseudoaleatorio a partir de la seed a el cual le haremos un xor bit a bit para cifrar el mensaje, y lo mismo para descifrarlo. Definido formalmente:

Dado un espacio de plaintext   igual al espacio de ciphertexts , un generador pseudoaleatorio  es un algoritmo eficiente determinista que mapea cadenas de bits  a cadenas de bits del conjunto . Por ello el tamaño del espacio de claves  será  con un espacio de claves definido por . Para cifrar con un PRG utilizaremos el mismo método que en el one time pad, tal que:

Este one time pad modificado se llama cifrado de flujo o stream cipher. Dónde la función  es un PRG. Como el tamaño del espacio de claves es menor que el espacio de mensajes, ya sabemos que no podemos conseguir seguridad perfecta, aun así, sí conseguimos que este cifrado cumpla ciertas nociones de seguridad (dentro de ellas la seguridad semántica como la más importante), podremos asegurar que el cifrado de flujo es seguro.

Suponemos que  es una cadena de bits aleatoria de tamaño , y r es una cadena de bits verdaderamente aleatoria de tamaño , de forma intuitiva, si un atacante no es capaz de ver la diferencia entre  y r, entonces tampoco podría diferenciar el resultado de un cifrado de flujo, del resultado de un one time pad. Y como sabemos que el one time pad es seguro, el cifrado de flujo que utiliza  también debería de ser seguro. Al igual que con las PRFs y PRPs, definimos esto formalmente con teoría de juegos:

Para  definimos como:

Sea  un PRG:

es un PRG seguro si para “eff” adversario  :

es “insignificante”.

Ejercicio: Sea   un PRG seguro dónde el espacio de salida es  , ¿son PRGs seguros las siguientes construcciones?:

SOLUCIONES:

1:

Si recordamos la tabla de verdad de la función AND () tenemos que:

Como podemos ver, en una cadena de bits en  verdaderamente aleatoria, cada bit tiene la misma probabilidad de ser un 0 que un 1 (), en cambio si hacemos un and de dos cadenas de bits en  pseudoaleatorias, cada bit tiene  probabilidades de ser un 1, y un  de ser un 0. Por ello un adversario ganaría el juego tal que:

El adversario consulta el oráculo, y recibe una cadena en  .

Calcula el peso de Hamming (número de unos) en la cadena de bits recibida.

Responde:

Si el peso de hamming está cerca de  responde: “es , o “

Si el peso de hamming está cerda de  responde: “es una cadena verdaderamente aleatoria, o “

El adversario ganaría con una ventaja de:

La cual para valores de  no pequeños es próxima a 1, por lo que el PRG definido sería completamente inseguro.

2:

Sabemos que el xor de una cadena indistinguible de aleatorio con una cadena fija de igual longitud, da de resultado otra cadena de igual longitud e indistinguible de aleatorio. Por lo que si alguien pudiera distinguir  de una cadena aleatoria, podría por consecuente distinguir  de una cadena aleatoria, contradiciendo la definición de que el generador  es seguro.

3:

También es un PRG seguro por exactamente el mismo razonamiento que en el caso 2

4:

Un adversario podría distinguir si es un PRG o un string verdaderamente aleatorio:

El adversario consulta el oráculo y recibe una cadena en

Divide la cadena en dos partes por la mitad, y responde:

Si la primera mitad es igual a la segunda mitad,

En otro caso,

El adversario ganaría con una ventaja de:

5:

Dado que  es un valor generado de forma aleatoria que desconocemos, y que  es indistinguible de una cadena aleatoria por definición, su concatenación también sería indistinguible de una cadena verdaderamente aleatoria.

Seguridad IND-CPA

Tal y como hemos definido hasta ahora los cifrados de flujo, tendríamos los mismos problemas que teníamos con el one time pad, entre ellos que si se repite el flujo de bits generado por el PRG tomando una clave como semilla para cifrar dos mensajes tal que:

y  , tendríamos que  lo cual haría al cifrado igual de inservible e inseguro que el two time pad.

Por este y otros muchos motivos, usar simplemente la clave aleatoria como semilla en un PRG seguro no se considera un cifrado de flujo seguro que se pueda utilizar en la práctica, pero ¿Qué noción de seguridad es la mínima considerada para definir si un cifrado es seguro?

En la práctica, decimos que un cifrado es capaz de mantener la confidencialidad de los mensajes que cifra si cumple la noción de seguridad IND-CPA (indistinguibilidad bajo ataque de texto plano elegido), vamos a formalizar esta definición:

Un cifrado ε, definido matemáticamente sobre    es IND-CPA seguro sí para “eff”:

En  el retador cifra el primero de los dos mensajes que nos ha llegado

En  el retador cifra el segundo de los dos mensajes que nos ha llegado

es “insignificante”.

Esta es una noción de seguridad mucho más estricta que las que estábamos viendo previamente, es trivial demostrar que ningún cifrado determinista puede ganar a un adversario eficiente en el juego definido previamente. Para conseguir IND-CPA tenemos dos opciones:

Cifrado basado en nonces:

Un nonce es un valor único que nunca se utiliza más de una vez con una misma clave, no hace falta que sea impredecible y se suele implementar como un contador o un valor aleatorio. Este es público y se puede o mandar en conjunto con el texto cifrado o sincronizarse el emisor y el receptor para ir utilizando los mismos nonces para los mismos mensajes.

Un cifrado con nonces se define como:

Nota: es importante recordar que el único requisito de un nonce es que NUNCA se puede repetir el mismo par  para cifrar dos mensajes.

Cifrado aleatorizado:

Usaremos un valor aleatorio  el cual sea generado de manera uniformemente aleatoria por una combinación de DRBG y TRNG, y lo usaremos para aleatorizar el texto cifrado tal que:

Un cifrado aleatorizado se define como:

Nota: a diferencia del cifrado basado en nonces, un cifrado aleatorizado tiene dos requisitos, el valor aleatorio  no se puede repetir para una misma clave  y adicionalmente el valor  tiene que ser impredecible por el adversario.

Dicho esto, la mayoría de cifrados actuales están basados en nonces debido a su mayor facilidad de implementación como un contador y a sus menores requisitos ya que un nonce no necesita ser impredecible.

Flujo de clave:

Debido a las necesidades de seguridad IND-CPA, necesitaremos definir cifrados de flujo basados en nonces, estos algoritmos utilizan un PRG, un nonce , y una clave  para generar un flujo de clave (o key stream) tal que:

De manera que:

Para cifrar:

Para descifrar

Se puede observar que las funciones para cifrar y descifrar son exactamente iguales simplemente cambiando el input entre el texto plano y el texto cifrado, es por ello que en muchas librerías criptográficas solo se utiliza una sola función “encrypt” en los algoritmos de cifrado de flujo tanto para cifrar como para descifrar.

Tipos de cifrado de flujo:

Desde una perspectiva de alto nivel, en la vida real podríamos distinguir claramente entre dos tipos de cifrados de flujo, cifrados con estado, o statefull ciphers, y cifrados basados en contadores.

Los cifrados de flujo con estado interno van evolucionando un estado interno a medida que se genera el flujo de clave, el estado se inicializa con la clave  y un nonce , y luego se va llamando a una función de update que va actualizando el estado interno para producir los bits del flujo de clave que requiera el algoritmo para cifrar el plaintext. Cifrados como el RC4 o el Grain-128a son cifrados de flujo statefull.

Por ejemplo, si cada función update generara 128 bits pseudoaleatorios, y quisiéramos cifrar un texto plano de 3x128 = 384 bits, inicializaríamos el estado interno con  y , y luego llamaríamos a la función update 3 veces para generar 384 bits pseudoaleatorios que usaríamos para cifrar el plaintext mediante un xor bit a bit.

Para descifrar el ciphertext deberíamos tener otra estancia del estado interno previa, e ir haciéndola evolucionar con update según fuéramos recibiendo los bloques del texto cifrado, después haríamos de nuevo el xor bit a bit de los bits pseudoaleatorios generados con el ciphertext.

Los cifrados de flujo basados en contadores producen bloques de flujo de tamaño fijo mediante el procesamiento de la clave , un nonce  y un contador  de manera que van evolucionando el contador y generando bloques de bits. Los cifrados de flujo de software modernos como el SALSA-20 o el CHACHA-20 utilizan este tipo de construcción.

Nota: El algoritmo de cifrado de flujo  normalmente esta implementado por debajo con una  dónde usamos como clave, y  como input, por ejemplo si relacionamos la construcción anterior con las primitivas pseudoaleatorias que hemos aprendido, tenemos que realmente los cifrados de flujo en modo contador utilizan una PRF para generar bloques de bits pseudoaleatorios de manera que construimos un PRG a partir de una PRF, y un cifrado de flujo a partir de un PRG. Como podemos observar y reiterando lo mencionado previamente, la criptografía simétrica moderna se basa casi al completo en PRFs y PRPs. El tamaño de entrada de la PRF, el tamaño de salida de la PRF y el tamaño de clave deben de ser lo suficientemente grandes como para hacer los ataques de fuerza bruta no viables, esto actualmente en la práctica es de un espacio mínimo de

Salsa-20:

Salsa20 es un cifrado de flujo diseñado por Daniel J. Bernstein en 2005.El algoritmo destaca por su simplicidad y velocidad. Está construido usando operaciones muy básicas para un procesador: sumas modulares, XORs y rotaciones de bits. Este tipo de diseño se conoce como ARX, por Addition, Rotation, XOR. Gracias a ello, Salsa20 es muy eficiente en software y no necesita instrucciones especiales de hardware para funcionar bien. Internamente organiza sus datos en una matriz de palabras de 32 bits y aplica repetidamente una función llamada quarter-round, que mezcla los valores hasta que el resultado parece aleatorio. La versión más conocida usa 20 rondas, de ahí el nombre Salsa20.

Una curiosidad importante es que Salsa20 fue presentado al proyecto eSTREAM, una iniciativa europea que buscaba seleccionar cifrados de flujo modernos, rápidos y seguros. Salsa20 terminó siendo uno de los algoritmos más destacados de esa competición, especialmente por su rendimiento y claridad de diseño. Además, su estructura influyó directamente en ChaCha20, una variante posterior también diseñada por Bernstein, que modifica la función interna de mezcla para mejorar la difusión y facilitar ciertas implementaciones.

Otra curiosidad es que Salsa20 tiene variantes como Salsa20/12 y Salsa20/8, que usan menos rondas para ganar velocidad a cambio de reducir el margen de seguridad. También existe XSalsa20, una extensión que permite usar nonces mucho más largos, lo que facilita evitar la reutilización accidental de nonce, uno de los errores más peligrosos en cifrados de flujo. En conjunto, Salsa20 es un ejemplo a seguir de cifrado moderno: pequeño, elegante, rápido y basado en una idea muy sencilla, pero con una mezcla interna suficientemente fuerte como para producir un flujo criptográficamente seguro. El diseño es tan elegante que su código cabe en 30 líneas:

Así como curiosidad, la mayoría de Ransomware y aplicaciones de cifrado end-to-end utilizan la variante CHACHA-20 del SALSA-20 por encima de otros cifrados estandarizados por el NIST como el AES.

Ejercicios:

Dado el juego IND-CPA, definir un adversario  que gane el juego con probabilidad 1 para un cifrado determinista.

Dado el cifrado de flujo con nonce definido como:

¿Qué propiedades debe de tener para ser seguro?

¿Cómo haríamos el descifrado de ?

¿Qué ocurre si se reutiliza el mismo nonce con la misma clave?

¿La clave necesita ser secreta?

¿El nonce necesita ser secreto?

¿El nonce necesita ser generado de forma aleatoria e impredecible?

¿Qué tamaño mínimo debería tener la clave para ser seguro el esquema?

¿Qué tamaño mínimo debería tener el nonce para ser seguro el esquema?

Dado el cifrado de flujo definido en el ejercicio anterior, supón que SC está implementado con un PRG seguro y una combinación de nonce y clave que hacen que sea seguro.

Demuestra que cumple la definición de seguridad de IND-CPA

¿Es un cifrado OW-CPA?

¿Es un cifrado NM-CPA?

Si repetimos el nonce para una misma clave, ¿sería OW-COA?

Dado un cifrado de flujo con contador

¿Es paralelizable?

¿Si substituimos la PRF interna por una PRP, sigue siendo seguro el esquema?

¿Que tamaño de entrada y de salida debe de tener la PRF como mínimo para que la construcción sea segura?

¿Si gestionamos el nonce por un valor generado uniformemente aleatorio, sería seguro el esquema?

SOLUCIONES:

1:

Un adversario puede construir un distinguidor trivial tal que:

El adversario elije  y  con

Manda a el oráculo  y , y recibe

Manda a el oráculo  y , y recibe

Sí  , el adversario devuelve , en otro caso devuelve

El adversario siempre acierta, ya que su ventaja contra el cifrado es:

esto refuerza la idea de que ningún cifrado determinista puede ser IND-CPA.

2:

¿Qué propiedades debe de tener para ser seguro?

debe tener un PRG seguro

debe de ser indistinguible de un string verdaderamente aleatorio para un adversario que no posea

El espacio de claves  debe de ser lo suficientemente grande para no permitir un ataque por fuerza bruta.

No debe repetirse nunca el mismo par  para cifrar dos mensajes distintos

La longitud del flujo generado debe respetar los límites del algoritmo.

¿Cómo haríamos el descifrado de ?

¿Qué ocurre si se reutiliza el mismo nonce con la misma clave?

Obtenemos  lo cual es suficiente para romper la propiedad OW del cifrado.

¿La clave necesita ser secreta?

Sí

¿El nonce necesita ser secreto?

No

¿El nonce necesita ser generado de forma aleatoria e impredecible?

Depende del algoritmo, en general basta con que sea único por clave

¿Qué tamaño mínimo debería tener la clave para ser seguro el esquema?

Hoy en día, 128 bits para un adversario clásico, y 256 bits para uno quántico.

¿Qué tamaño mínimo debería tener el nonce para ser seguro el esquema?

No existe un único mínimo universal. Depende de:

Cómo se genere.

Cuántos mensajes se cifren con la misma clave.

Si se utiliza un contador o valores aleatorios.

Los requisitos concretos del algoritmo.

3:

Demuestra que cumple la definición de seguridad de IND-CPA

El esquema es IND-CPA porque siempre que el nonce no se repita con la misma clave, el flujo  es indistinguible de un string verdaderamente aleatorio, por ello el criptograma  también parece aleatorio para cualquier atacante que no conozca , incluso aunque pueda elegir mensajes y obtener sus cifrados. En consecuencia, no puede distinguir en el juego IND-CPA con una probabilidad mayor que  si o .

¿Es un cifrado OW-CPA?

Sí un esquema es IND-CPA seguro, también es OW-CPA seguro, porque IND-CPA es una noción de seguridad mucho más fuerte que OW-CPA.

¿Es un cifrado NM-CPA?

No es NM-CPA, aunque pueda ser IND-CPA cuando los nonces no se repiten. El motivo es que el cifrado mediante XOR es maleable: un adversario puede modificar el criptograma de forma controlada y provocar una modificación predecible en el texto descifrado, estos ataques se llaman bit-flipping attack.

Si repetimos el nonce para una misma clave, ¿sería OW-COA?

Si tenemos suficientes mensajes cifrados, No, ya que

4:

¿Es paralelizable?

Sí, un cifrado de tipo contador siempre es paralelizable.

¿Si substituimos la PRF interna por una PRP, sigue siendo seguro el esquema?

Como dice el PRP switching lemma, si  es lo suficientemente grande, sí.

¿Qué tamaño de entrada y de salida en bits debe de tener la PRF como mínimo para que la construcción sea segura?

En la práctica, el tamaño debe de ser por lo menos de 128 bits para ambas.

¿Si gestionamos el nonce por un valor generado uniformemente aleatorio, sería seguro el esquema?

Es seguro si  es lo suficientemente grande como para que la probabilidad de que se generen dos nonces iguales definida por el fenómeno de la paradoja del cumpleaños:

Es una probabilidad insignificante.

6. Cifrados de bloque

Un cifrado de bloque al igual que cualquier cifrado, está compuesto de dos algoritmos  que son inversos respecto del otro, dónde  cifra y  descifra, también cumple la propiedad de cualquier cifrado:

Si has seguido los temas anteriores, la definición de seguridad de un cifrado de bloque es lo mismo que la de cualquier cifrado, la salida del cifrado  debe de parecer aleatoria ante los ojos de un adversario eficiente que no conozca .

Por ello, podemos afirmar que un cifrado de bloque seguro es exactamente lo mismo que una permutación pseudoaleatoria segura (PRP) dónde el tamaño de entrada y salida  es lo suficientemente grande

Cifra tal que:

Y descifra tal que:

Es tan simple como parece, al igual que en cualquier PRP, en un cifrado de bloque se cumple que  sin embargo, no se cumple que  en todos los casos.

Hay dos valores principalmente que caracterizan un cifrado de bloque, el tamaño de bloque y el tamaño de clave.

Actualmente la mayoría de cifrados de bloque tienen 64 bits de tamaño de bloque o 128 bits con algunas excepciones contadas teniendo 256 bits. Pero ¿porque ese tamaño y no  o ?

Es importante que los bloques de un cifrado por bloques no sean demasiado grandes para minimizar tanto la longitud del texto cifrado como el consumo de memoria. Los cifrados por bloques transforman primero los datos de entrada en una secuencia de bloques, lo que significa que para cifrar un mensaje de 16 bits cuando los bloques son de 128 bits, es necesario convertir el mensaje en un bloque de 128 bits para que el cifrado por bloques pueda procesarlo y devolver un texto cifrado de 128 bits.

Cuanto más anchos son los bloques, mayor es esta sobrecarga. Para procesar un bloque de 128 bits, se necesitan al menos 128 bits de memoria. Los bloques de 64, 128 o incluso 512 bits son lo suficientemente cortos como para caber en los registros de la mayoría de las CPU o para implementarlos utilizando circuitos de hardware dedicados, lo que permite implementaciones eficientes en la mayoría de los casos. Sin embargo, los bloques más grandes (por ejemplo, de varios kilobytes de longitud) pueden tener un impacto notable en el coste y el rendimiento de las implementaciones.

Cuando la longitud de los textos cifrados o el consumo de memoria son críticos, es posible haya que utilizar bloques de 64 bits, ya que estos producen textos cifrados más cortos y consumen menos memoria. De lo contrario, son preferibles los bloques de 128 bits o más grandes, principalmente porque las CPU modernas suelen procesar los bloques de 128 bits de forma más eficiente que los de 64 bits y son más seguros.

Pregunta: ¿Qué pasaría si utilizamos un cifrado de bloque con un tamaño de bloque demasiado pequeño, digamos 32 bits, y lo utilizamos en un esquema que debe tener seguridad OW-CPA?

Solución: Un bloque de 32 bits, solo puede tomar  valores distintos, esto en criptografía es un número relativamente pequeño, un atacante en un esquema CPA podría construir una tabla con todas las correspondencias de texto plano – texto cifrado, permitiendo cifrar y descifrar sin conocer la clave.

Tipos de cifrado de bloque:

Desde un punto de vista de alto nivel, podemos distinguir principalmente dos tipos de cifrado de bloque según su construcción:

Redes de Feistel:

En 1970 un ingeniero que trabajaba en IBM llamado Horst Feistel diseñó un cifrado de bloque llamado “Lucifer” que funcionaba de la siguiente manera:

Dividimos el input del cifrado de bloque en dos mitades de igual tamaño,  y

Generamos con un algoritmo de Key Schedule  subclaves a partir de la clave inicial, estas subclaves se llaman  (round Keys)

Intercambiamos los valores de  y

Volvemos al paso 3, y repetimos  veces

Concatenamos  y  y lo devolvemos como bloque de salida.

Esta función se llama esquema de Feistel, es trivial observar que utiliza una  segura para construir un cifrado de bloque que actúa como una  segura. Como toda  segura también es una  segura si  es lo suficientemente grande, también se puede usar una  como función en la red de Feistel.

El algoritmo más famoso que utiliza una red de Feistel es el Data Encryption Standard (DES), el cual tiene un tamaño de clave  de 64 bits, sin embargo 8 de esos bits se utilizan como bits de paridad dentro de la definida, por lo cual el DES tiene un espacio de clave real de  Esto equivale a  (72 cuatrillones) claves posibles, un espacio de clave que hoy en día es insuficiente y se puede romper por fuerza bruta.

La elección de un tamaño de clave tan pequeño se debe a que cuándo el DES fue diseñado en los años 70, 72 cuatrillones parecían un número inalcanzable, esta afirmación se cayó a cachos cuándo en el año 1998 DES fue crackeado por fuerza bruta con un cluster de ASICs personalizados con un valor de 250.000 dólares en menos de 24 horas.

Hoy en día hay muchos algoritmos seguros que utilizan una red de Feistel con claves de 128 bits o mayores: Twofish, CAST-256, Camellia… a día de hoy la mayoría de cifrados de bloque suelen preferir la redes de permutación-substitución (SPN) frente a redes de Feistel debido a su mayor eficiencia, mejor difusión, y su diseño más flexible y matemáticamente analizable, aun así las redes de Feistel siguen siendo completamente seguras y usables para construir cifrados de bloque.

Ejercicio: DES fue mejorado a Triple-DES dónde se hacen tres operaciones seguidas de DES para conseguir una seguridad computacional de  bits, ¿Por qué Doble DES con un tamaño de clave de 128 bits con 112 bits de seguridad, no tiene una seguridad computacional de  bits de seguridad (ataque meet-in-the-middle)

Solución: Doble DES no proporciona 112 bits de seguridad porque existe el ataque meet-in-the-middle. Un atacante que conozca un par  puede calcular  para las  claves posibles, y  para las  claves posibles, y después buscar la coincidencia dónde  . El coste es de  bits de memoria, y  operaciones de DES aproximadamente, esto es una seguridad efectiva muy inferior a .

Redes de Permutación-Substitución:

Tal y como menciona el propio nombre, las redes de permutación-substitución consiguen dotar de confusión y difusión al cifrado mediante substituciones y permutaciones respectivamente.

La substitución suele aparecer en las llamadas S-boxes que representan una operación altamente no lineal que transforman fragmentos de unos pocos bits (4 o 8 normalmente), de tal manera que los inputs y los outputs a las S-boxes deben de estar relacionados con ecuaciones muy complejas y altamente no lineales.

La permutación suele estar representada con rotaciones y multiplicaciones de matrices que mezclan los bits de forma lineal de tal manera que un cambio en un solo bit de entrada del input tiene una probabilidad de ½ de cambiar todos los bits del output individualmente.

La clave, al igual que en el esquema de Feistel, se pasa de input a un algoritmo de Key Schedule que produce  round keys, las cuales son utilizadas una por ronda dentro de la red de permutación-substitución

Caso de estudio, AES:

El AES es el cifrado más utilizado del mundo. Antes de la adopción del AES, el cifrado estándar en uso era el DES, con su ridícula seguridad de 56 bits, así como la versión mejorada del DES conocida como Triple DES, o 3DES. Aunque el 3DES ofrece un mayor nivel de seguridad (112 bits de seguridad), es ineficiente porque la clave debe tener una longitud de 168 bits para conseguir 112 bits de seguridad, y es lento en software (el DES se creó para ser rápido en circuitos integrados, no en CPU convencionales). El AES soluciona ambos problemas. El NIST estandarizó el AES en 2000 como sustituto del DES, momento en el que se convirtió en el estándar de cifrado de facto a nivel mundial. La mayoría de los productos de cifrados comerciales actuales son compatibles con el AES, y la NSA lo ha aprobado para proteger información de top secret. (Algunos países prefieren utilizar sus propios cifrados, en gran parte porque no quieren usar un estándar estadounidense, pero el AES es, en realidad, más belga que estadounidense).

AES opera sobre bloques de 128 bits organizados como una matriz interna de 4×4 bytes llamada state; a partir de una clave de 128, 192 o 256 bits genera subclaves mediante el key schedule y aplica 10, 12 o 14 rondas respectivamente. Tras una ronda inicial de AddRoundKey XOR entre el estado y la subclave, cada ronda transforma el estado con SubBytes, donde cada byte se sustituye usando una S-box no lineal; ShiftRows, que desplaza cíclicamente las filas para dispersar bytes entre columnas; MixColumns, que mezcla cada columna mediante operaciones en el campo finito GF(2⁸) para aportar difusión; y otra vez AddRoundKey. La última ronda omite MixColumns. En conjunto, AES combina sustitución no lineal, permutación, mezcla algebraica y XOR con subclaves para que pequeños cambios en la clave o en el texto claro produzcan cambios aparentemente aleatorios en el texto cifrado.

AES es tan seguro como un cifrado de bloque de 128 bits puede ser a nivel teórico, y se espera que nunca pueda ser roto por criptoanálisis. AES es seguro fundamentalmente porque todos los bits de output dependen de todos los bits de input de una forma pseudoaleatoria y compleja dependiente de la clave.

Aun así, no hay prueba formal de que AES sea inmune a todos los ataques posibles (no la hay de ningún cifrado de bloque como tal) ya que no sabemos cuáles son todos los ataques posibles. Pero muchos científicos y criptoanalistas han intentado romper AES y han fallado catastróficamente, por ello hay muchas cosas de las que un criptógrafo se tiene que preocupar cuando aplica criptografía, pero la seguridad del AES no es una de ellas.

Modos de operación de cifrados de bloque:

Hasta ahora hemos definido un cifrado de bloque como una permutación pseudoaleatoria segura parametrizada por una clave. Sin embargo, toda PRP opera sobre un dominio de tamaño fijo: en el caso de AES, por ejemplo, el tamaño de bloque es de 128 bits, es decir,. Esto plantea una limitación inmediata: por sí solo, AES únicamente permite transformar bloques de exactamente 128 bits. Entonces, ¿cómo podemos cifrar mensajes de longitud arbitraria, como archivos, comunicaciones de red o bases de datos completas?

La respuesta está en los modos de operación de los cifrados de bloque. Un modo de operación define cómo aplicar repetidamente una primitiva de cifrado de bloque para proteger mensajes de tamaño variable. En otras palabras, mientras que un cifrado de bloque nos proporciona una transformación segura para un único bloque, el modo de operación determina cómo encadenar, combinar o autenticar múltiples bloques para construir un esquema de cifrado práctico.

Es importante subrayar que, en criptografía aplicada, la seguridad del cifrado de bloque como primitiva rara vez es el punto débil. El verdadero peligro suele aparecer en la elección, implementación y despliegue del modo de operación. Estos modos son extremadamente sensibles a detalles aparentemente menores: reutilizar un IV o nonce, emplear padding de forma incorrecta, revelar diferencias de error, no autenticar el ciphertext o confundir confidencialidad con integridad puede convertir un sistema aparentemente seguro en uno completamente vulnerable.

La historia de la criptografía aplicada está llena de ejemplos donde no falló el cifrado de bloque subyacente, sino su modo de uso. El modo CBC, por ejemplo, fue protagonista de ataques reales contra TLS, como BEAST, que explotaba IVs predecibles en TLS 1.0, y Lucky13, un ataque de canal lateral basado en diferencias de tiempo al procesar padding y MACs en suites CBC; ambos mostraron que incluso pequeñas sutilezas en el protocolo podían permitir la recuperación de información sensible.  De forma similar, los ataques de tipo padding oracle han afectado durante años a implementaciones reales de CBC, permitiendo a un atacante aprender información del plaintext observando errores, tiempos de respuesta o comportamientos distintos del servidor.

Estos ejemplos ilustran una lección central: un modo de operación no es un simple detalle de implementación, sino una parte esencial del diseño criptográfico. Elegir un modo inseguro, usarlo fuera de sus hipótesis o ignorar sus requisitos puede anular por completo las garantías de seguridad de la primitiva subyacente. Por ello, al estudiar los modos de operación no solo analizaremos sus fórmulas y propiedades teóricas, sino también sus condiciones de uso, sus límites y los errores que históricamente han provocado fallos catastróficos en sistemas reales.

ECB:

El modo ECB (Electronic Codebook Mode) es la elección que sería más obvia, simplemente dividimos un plaintext  en bloques  dónde cada bloque tiene un tamaño equivalente al tamaño de bloque del cifrado que vayamos a utilizar, y procesamos cada bloque independientemente calculando:

Visualmente se vería tal que:

Ejercicio:

¿Es ECB paralelizable?

¿Es ECB OW-CPA?

¿Es ECB IND-CPA?

¿Es ECB NM-KPA?

Soluciones:

Si, completamente

Sí, sí la PRP es segura y el tamaño de bloque es lo suficientemente grande, recuperar el mensaje completo significaría invertir el cifrado sin conocer la clave.

El pingüino sigue siendo visible (No es IND-CPA)

No, un cifrado NM-KPA evita que un atacante pueda generar un cifrado válido que tenga una relación significativa con el mensaje original. En ECB un atacante podría copiar bloques, eliminar bloques y reordenar bloques a su antojo, obteniendo un nuevo cifrado válido relacionado con el anterior

Es sencillo darse cuenta de que el modo ECB es totalmente inseguro y nunca debe usarse como cifrado. Es totalmente determinista por lo cual no es IND-CPA, además es totalmente maleable.

ECB es básicamente como si coges una imagen y haces un mapeo de cada píxel a otro color de manera que cada color siempre mapee al mismo color, el resultado es tan esperado como inseguro.

CBC:

El modo CBC (Cipher Block Chaining) es como el ECB, pero con un pequeño reajuste que marca una gran diferencia, en vez de cifrar el bloque número  como:  , lo ciframos como:  dónde   es el bloque que ha sido cifrado previamente. Cuando ciframos el primer bloque, no tenemos un bloque previo cifrado, por lo que usaremos un vector de inicialización (IV) tal que: , el cifrado funciona como se muestra en la siguiente figura:

Ejercicio:

¿Cómo descifraríamos con CBC?

¿Es CBC paralelizable?

Si en una transmisión de mensaje cifrado con CBC se pierde un bloque, ¿Cuántos bloques de texto plano perderíamos?

¿Qué tamaño debe de tener el IV?

¿Es CBC OW-CPA con el IV fijo a un aleatorio e impredecible?

¿Es CBC OW-CPA con el IV fijo a un valor constante?

¿Es CBC NM-KPA?

¿Es CBC IND-CPA con el IV fijo a un valor contante?

¿Es CBC IND-CPA con el IV como un valor aleatorio e impredecible?

¿Es CBC IND-CPA con el IV fijo a un contador que asegura un IV único de forma determinista?

Solución:

El cifrado no es paralelizable, el descifrado sí, aunque se necesita tener el bloque que vamos a descifrar, y el anterior, para poder paralelizarlo

Perderíamos dos bloques, el que hemos perdido, y el posterior al que hemos perdido, a no ser que sea el último bloque, en cuyo caso perderíamos uno solo.

El mismo que el tamaño de bloque.

Sí, si la PRP es segura, y el IV es verdaderamente aleatorio en el sentido de que ha sido generado a partir de una distribución uniformemente aleatoria.

Sí, si la PRP es segura.

No, es totalmente vulnerable a bit flipping attacks, ya que la fórmula de descifrado de CBC es:   , un atacante que conozca cierta información sobre el plaintext puede modificar  para provocar cambios controlados en . Por ejemplo, supongamos que una aplicación cifra el siguiente texto: usuario=juan;admin=0, un atacante podría modificar el bloque anterior y provocar que admin=1.

Los códigos ASCII son: , la diferencia es . Por lo que el atacante solo tendría que invertir ese bit correspondiente en .

No, ya que, si en CBC ponemos el IV constante, se convierte en un cifrado totalmente determinista. Y ya hemos demostrado que ningún cifrado determinista puede ser IND-CPA.

Sí, siempre que el IV sea impredecible para cualquier adversario “ppt” tal que el IV es generado uniformemente al azar.

No, esto se debe a que CBC con IV predecible es vulnerable a un ataque que rompe la seguridad IND-CPA del cifrado (Este ataque se llama BEAST, y rompió TLS 1.0 de manera catastrófica). El ataque de forma resumida funciona así:

Sí el IV es predecible, la ventaja sería:

Lo cual significa que CBC con IV predecible no tiene seguridad IND-CPA

Conclusión:

CBC hace que cada bloque de texto cifrado dependa de todos los bloques previos de texto cifrado, y si está correctamente implementado, asegura que dos textos planos que son cifrados con la misma clave resultan en dos textos cifrados diferentes, asegurando una fuerte seguridad semántica (o IND-CPA).

El IV como en todo cifrado, es un valor público que puede ser conocido por el atacante sin vulnerar el cifrado, normalmente se manda como parte de la cabecera del mensaje junto a el ciphertext.

Como cifrar mensajes dónde su longitud no es múltiplo del tamaño de bloque en ECB y CBC:

El problema de los modos ECB y CBC es que el último bloque no tiene porque se múltiplo del tamaño de bloque del cifrado de bloque subyacente. Por ejemplo, si un plaintext tiene 20 bytes de tamaño, el primer bloque lo cifraríamos sin problema al ser 16 bytes, pero ¿qué haríamos con los 4 bytes restantes? Lo más intuitivo sería padearlo todo a ceros, pero entonces ¿cómo podríamos diferenciar este texto cifrado de uno de 32 bytes dónde los últimos 12 bytes son todo ceros?, para solucionar este problema, hay dos métodos estandarizados:

PKCS#7 padding:

El padding definido en el estándar PKCS#7 es tan simple como: si queda 1 byte por rellenar en el último bloque, poner ese byte al valor 0x01. Si quedan 5 bytes, poner los 5 bytes a los valores 0x05. Si quedan 13 bytes por rellenar, poner los 13 bytes a los valores 0x0D.

Hay una excepción, y es que, si el último bloque es múltiplo del tamaño de bloque, hay que añadir un bloque entero con todos los bytes en el valor 0x00.

Cuando hay que descifrar, simplemente se descifra como se haría siempre en ECB/CBC, y se comprueba que el padding es correcto. Algo negativo de el padding es que incrementa el tamaño del ciphertext respecto del plaintext en como mínimo 1 byte, y como máximo n bytes igual al tamaño de bloque del cifrado subyacente.

NOTA: Un descifrado con padding nunca debe de devolver al atacante la información de si el padding del plaintext es válido. Si lo hace hay un ataque tipo CCA llamado padding oracle attack que hace fallar al cifrado espectacularmente:

(Explicar el ataque si vamos bien de tiempo)

Ciphertext stealing

Ciphertext Stealing (CTS) permite cifrar mensajes cuya longitud no es múltiplo del tamaño de bloque sin añadir padding, modificando únicamente los dos últimos bloques: primero se cifra el penúltimo bloque normalmente para obtener un bloque intermedio; después, el último bloque parcial se completa con una parte de para formar un bloque completo que sí puede cifrarse, y finalmente el propio se divide entre los dos últimos bloques de salida (uno completo y otro parcial), de modo que el ciphertext total tiene exactamente la misma longitud que el plaintext y no requiere padding, manteniendo la estructura básica de CBC pero “robando” bits del bloque anterior para completar el último.

El ciphertext stealing es objetivamente mejor que el padding porque no alarga el tamaño de el ciphertext respecto al plaintext, y no tiene ataques de padding Oracle, aun así, es mucho menos utilizado por su dificultad de correcta implementación y falta de estandarización.

Pregunta: ¿Cómo sería el proceso de descifrar con ciphertext stealing?

Respuesta:

Desciframos  y conseguimos  , conseguimos con esto

Concatenamos  , y desciframos para conseguir

Seguimos el proceso normal de CBC para conseguir el resto del texto plano

CTR:

El modo CTR (Counter mode) apenas puede parecerse un cifrado por bloques, ya que básicamente coge la construcción de cifrado de flujo por contador, y substituye su PRF segura por una PRP segura actuando como un cifrado de bloque.

En el modo CTR el algoritmo de cifrado por bloques no transforma los datos de texto plano. En su lugar, cifra bloques compuestos por un contador y un IV. Un contador es un número entero que se incrementa para cada bloque. No debe haber dos bloques que utilicen el mismo contador dentro de un mensaje, pero diferentes mensajes pueden utilizar la misma secuencia de valores de contador (1, 2, 3, . . .). El IV debe de estar implementado como un nonce, que es un número que se utiliza solo una vez por clave y es el mismo para todos los bloques.

Para descifrar un ciphertext, como el XOR es biyectivo, simplemente tenemos que realizar exactamente la misma operación, pero haciendo XOR de cada bloque de ciphertext con la salida correspondiente de la PRP.

Ejercicio:

¿Es CTR paralelizable?

¿CTR requiere un esquema de padding o ciphertext stealing?

¿Cuál es el número de mensajes que se puede cifrar en CTR con una clave?

¿Se necesita  para implementar el modo?

¿Si en vez de  usáramos  para construir el CTR, sería igual de seguro?

¿Es CTR IND-CPA con el IV fijo a un valor contante?

¿Es CTR IND-CPA con el IV aleatorio?

¿Es CTR IND-CPA con el IV implementado como un contador determinista?

¿Es mejor implementar el IV como un contador o como un valor aleatorio? ¿Se podrían combinar ambas opciones?

¿Es CTR NM-KPA?

¿Es CTR OW-KPA con IV fijo y constante?

¿Es CTR OW-COA con IV fijo y constante?

Solución:

Sí, completamente, tanto el cifrado como el descifrado

No, CTR convierte el cifrado de bloque en uno de flujo con contador, y al igual que en todos los cifrados de flujo, no es necesario el padding.

Depende del tamaño del IV, por ejemplo, si el IV es de 64 bits, se podrían cifrar teóricamente  mensajes con una misma clave, o si es de 96 bits, se podrían cifrar  aunque normalmente se cambia la clave antes de estar remotamente cerca de ese límite teórico.

No, CTR solo necesita una dirección de la PRP segura

Sí, no habría ningún problema siempre que la PRP sea segura

No, al igual que CBC, CTR con IV fijo, se comporta como un cifrado determinista, y ningún cifrado determinista puede ser IND-CPA seguro

Sí, siempre que el IV sea escogido uniformemente al azar, y tenga un tamaño lo suficientemente grande como para que la probabilidad de repetición sea despreciable.

Sí, suponiendo que nunca se generarán suficientes IVs para una misma clave de manera que desborde el tamaño del contador.

En CTR suele ser mejor implementar el IV como un nonce o contador, porque garantiza su unicidad de forma determinista, siempre que nunca se reinicie, desborde o repita con la misma clave; un valor aleatorio también es válido, pero introduce una pequeña probabilidad de colisión que aumenta con el número de mensajes, a cambio evita la gestión y almacenamiento de contadores.  
También es una opción válida y de hecho muy usada el combinar ambos.

No, CTR es completamente maleable de una forma mucho más sencilla que ECB Y CBC, ya que las modificaciones son mucho más precisas, solo se aplican a los bits correspondientes, y no corrompen bloques adyacentes.  
Por ejemplo, si invertimos un bit en  , ese mismo bit se invertirá en .

No, el modo CTR con IV fijo y constante hacer que recuperar el flujo de clave sea tan fácil como calcular , en el modelo KPA tenemos varios pares de , por lo que sería trivial simplemente recuperar el flujo de clave, y poder descifrar ciphertexts futuros tal que:   .

En el modelo de ataque COA el adversario posee varios textos cifrados., como todos tienen el mismo flujo de clave, podemos obtener la diferencia de varios plaintexts (), y como todos los lenguajes siguen distribuciones de caracteres específicas, saber esta diferencia de plaintexts es suficiente para poder recuperar el flujo de clave .

CTR hace que cada bloque de texto cifrado sea diferente, y si está correctamente implementado, asegura que dos textos planos que son cifrados con la misma clave resultan en dos textos cifrados diferentes, asegurando una fuerte seguridad semántica (o IND-CPA).

El IV como en todo cifrado, es un valor público que puede ser conocido por el atacante sin vulnerar el cifrado, normalmente se manda como parte de la cabecera del mensaje junto a el ciphertext. En el caso del modo CTR, tendrá menos tamaño que el tamaño de bloque del cifrado (normalmente 64 o 96 bits para un cifrado con tamaño de bloque de 128 bits) , y suele estar implementado con un contador determinístico que asegure un IV único por mensaje cifrado bajo una misma clave.

Seguridad IND-CCA

Aunque ya hemos visto varios cifrados que cumplen la noción de seguridad IND-CPA, esta no siempre es suficiente para garantizar la seguridad en un caso de uso real. En la mayoría de los casos el mínimo de seguridad que queremos en un cifrado es IND-CCA(IND-CCA2).

El modelo de ataque CCA se compone en tres fases:

El adversario interactúa con el oráculo en modelo CCA tal que:

El adversario puede mandar textos planos arbitrarios dónde todo  y recibir los correspondientes textos cifrados  dónde todo .

El adversario puede mandar textos cifrados arbitrarios  dónde todo  y recibir los correspondientes textos planos  dónde todo  .

El adversario manda una IND-CCA query tal que:

El adversario manda al oráculo   dónde

El oráculo coge un bit generado de forma uniformemente aleatoria , y cifra tal que  , y devuelve  al adversario

El adversario puede volver a interactuar con el oráculo en modelo CCA con la excepción de que no puede pedir , tal que:

El adversario puede mandar textos planos arbitrarios dónde todo  y recibir los correspondientes textos cifrados  dónde todo .

El adversario puede mandar textos cifrados arbitrarios  dónde todo  y recibir los correspondientes textos planos  dónde todo  .

Finalmente, el adversario devuelve  si cree que el retador cifró el primero de los dos mensajes al recibir el reto  , y devuelve  si cree que el retador cifró el segundo de los dos mensajes al recibir el reto .

Esto definido formalmente se vería tal que:

Un cifrado ε, definido matemáticamente sobre    es IND-CCA seguro sí para “eff” :

En  el retador cifra el primero de los dos mensajes de la CCA query.

En  el retador cifra el segundo de los dos mensajes de la CCA query.

es “insignificante”.

IND-CCA es la noción de seguridad más estricta que hay y el estándar actual para todos los cifrados utilizados en el mundo real.

Ejercicio:

¿De todos los cifrados estudiados previamente, hay algún cifrado que tenga la noción de seguridad IND-CCA? ¿Por qué?

Es trivial demostrar que para que un cifrado sea IND-CCA tiene que ser IND-CPA y tener integridad del texto cifrado (INT-CTXT).

Todos los cifrados estudiados hasta ahora son maleables, y no tienen integridad del texto cifrado, por lo cual es imposible que ganen el juego IND-CCA contra un adversario PPT eficiente.

Ejercicio:

En la empresa de Telegram, han decidido crear su propio modo de cifrado de bloque que aseguran que a diferencia de los modos ECB, CBC Y CTR, es un modo que cumple la meta de seguridad de no maleabilidad. Funciona de la siguiente manera:

y  son dos vectores de inicialización de 128 bits que se generan de forma aleatoria e impredecible, la clave  es de 128 bits y se elige de forma uniformemente aleatoria. La PRP elegida es AES.

Un bando ha decidido implementar este esquema de cifrado que dice garantizar la no maleabilidad para que un cliente pueda mandar una transacción a un banco, y este la haga efectiva. Un adversario ha interceptado un plaintext y su ciphertext correspondiente de un tal Javier, el plaintext de 32 bytes (en ASCII) es el siguiente: “pagar_284427_euros_a_Juan_mañana”. Explica porque un tal Luis acaba de recibir 999999 euros y Javier está muy enfadado.

Funciones resumen (Hash functions)

Hasta ahora hemos estudiado esquemas de cifrado que alcanzan seguridad IND-CPA y hemos explicado por qué no es posible lograr resistencia frente a ataques CCA sin incorporar mecanismos de integridad en el texto cifrado.

A partir de este punto dejaremos momentáneamente de lado los cifrados para centrarnos en otras construcciones criptográficas que, a diferencia de estos “orientados a garantizar la confidencialidad”, se enfocan en proporcionar integridad y autenticidad.

¿Qué es una función hash?

Al contrario de un PRG que genera un flujo de bits largo a partir de una semilla corta, las funciones de hash cogen un string de bits largo, y generan una salida de bits corta llamada hash, tal que:

Una función hash  está definida matemáticamente sobre  siendo  todo el conjunto de mensajes de entrada a la función posibles, y siendo  todo el conjunto de hashes posible. Dónde  es una función eficiente tal que:

El mensaje m puede tener una longitud de 0 a infinitos bits, en cambio el hash resultando de  tiene un tamaño fijo de bits en el espacio  , siendo  la longitud fija de los hashes resultantes de aplicar  a cualquier mensaje .

Nota: No todas las funciones de hash son seguras criptográficamente hablando, por ejemplo, las que se utilizan en estructuras de datos como mapas de hash están diseñadas priorizando la eficiencia, y no la seguridad. En este tema nos centraremos únicamente en las funciones de hash criptográficas

Seguridad de una función de hash

Las nociones de seguridad de una función resumen son muy diferentes a las utilizadas en los cifrados dónde buscábamos propiedades como la indistinguibilidad o la no maleabilidad. Esto se debe a que las funciones de hash en criptografía se usan mayoritariamente como primitiva subyacente a otras construcciones criptográficas para garantizar la integridad de los datos.

Por ello la seguridad de una función hash se basará mayoritariamente en la impredecibilidad de sus salidas, en las siguientes secciones definiremos esto formalmente.

Resistencia a Preimágenes

Una preimagen de un hash  es cualquier mensaje  que cumpla la propiedad de que . Por ello la resistencia a preimágenes describe la seguridad que nos garantiza una función de hash  de que dado cualquier hash aleatorio , un adversario “ppt eficiente” no va a ser de encontrar una preimagen  de ese hash .

Cuando hablamos de encontrar una preimagen de un hash, no estamos hablando de invertir un hash, esto es de hecho imposible aún con una capacidad de computación infinita. Por ejemplo, dado una función de hash  dónde  , aplicamos  sobre un mensaje aleatorio, y nos da de resultado:

Aún si existe un adversario ficticio con una capacidad de cómputo ilimitada, no sería capaz de determinar el mensaje aleatorio que produce ese hash solo con la información de cuál es el hash, debido a que hay infinitos mensajes que producen ese hash ya que el espacio de  es infinito. El adversario con capacidad de cómputo ilimitada encontraría infinitos mensajes  entre los cuales probablemente uno sería el mensaje aleatorio elegido inicialmente, pero el adversario sería incapaz de saber cuál de todos los mensajes que cumplen  es el mensaje que inicialmente hemos elegido.

Por ejemplo, hay  posibles hashes para una función  dónde   lo que es equivalente a , pero si estamos operando sobre mensajes de 2048 bits (dónde hay  mensajes posibles, significaría que de media cada  de 256 bits, tendrá de media  preimágenes de 2048 bits cada una, buena suerte encontrando el mensaje original, solo por referencia el número de átomos en el universo observable se estima en .

En la mayoría de los casos en los que se usan funciones de hash, basta con encontrar cualquier  que resulte un  dado previamente para considerar  insegura.

Una función de hash  se considera resistente a preimágenes si dado un hash  es computacionalmente difícil encontrar un mensaje  tal que  , esto significa que   eficiente que realiza  consultas, la ventaja debe de ser despreciable, tal que:

Esto significa que dado un hash  , ningún adversario PPT puede encontrar una preimagen con probabilidad significativamente mayor que fuerza bruta. Si  tiene un espacio de salida  y realiza  intentos, la probabilidad de éxito aproximada será:

Una función hash  se considera resistente a segunda preimagen si dado un mensaje , es computacionalmente difícil encontrar otro mensaje  tal que

Formalmente todo  eficiente, la siguiente ventaja debe de ser despreciable:

Esto significa que dado un mensaje concreto , ningún adversario PPT eficiente puede encontrar otro mensaje  con el mismo hash que  con probabilidad significativamente mejor que fuerza bruta. Para una  con un espacio de salida , un adversario que realiza  intentos, tendrá una probabilidad de éxito aproximada de:

Resistencia a Colisiones

Da igual que  sea, toda función hash criptográfica cumple que  donde  suele tener tamaño infinito, por ello siempre habrá colisiones debido a el principio del palomar. El cual dice si hay  agujeros,  palomas, y , siempre habrá al menos un agujero con dos palomas.

Aunque las colisiones sean inevitables, deben de ser computacionalmente difíciles de encontrar en una función de hash  criptográfica. Por ello un adversario no debería de ser capaz de encontrar dos mensajes . Una función hash  se considera resistente a colisiones si  eficiente, la siguiente ventaja debe de ser despreciable:

Esto significa que dada una función de hash , ningún adversario PPT eficiente puede encontrar dos mensajes que se mapeen al mismo hash con probabilidad significativamente mejor a fuerza bruta. Si  tiene un espacio de salida  y un adversario realiza  intentos, la probabilidad de éxito viene definida por la paradoja del cumpleaños, y será de:

Ejercicio:

¿Qué es más fácil encontrar, primeras preimágenes o segundas preimágenes?

¿Cómo encontrarías una segunda preimagen de una función hash que no tiene resistencia a preimágenes, y dónde   ?

¿Una función con resistencia a colisiones, implicará resistencia a segunda preimagen?

¿Qué seguridad de resistencia a preimágenes tendrá un hash criptográfico dónde ?, ¿y de segundas preimágenes?, ¿y de resistencia a colisiones?

Respuesta:

Ninguna es significativamente más fácil que la otra en una función hash ideal: tanto encontrar una primera preimagen como una segunda preimagen requiere del orden de  operaciones.

Si no tiene resistencia a preimágenes, significa que un adversario puede calcular fácilmente cualquier  dado simplemente . Por lo que partiendo de un  arbitrario, calculamos  , y como podemos calcular preimágenes para  de forma fácil porque no tiene resistencia a preimágenes, basta con encontrar una preimagen distinta a  para ser considerada una segunda preimagen.

Sí, la búsqueda de una segunda preimagen es un escenario mucho más restrictivo que la búsqueda de una colisión ya que uno de los dos mensajes ya está fijado. Por lo que, si existiera un método eficiente para encontrar segundas preimágenes, podríamos elegir un mensaje , y aplicarle ese método para encontrar una colisión .

El hash tendrá una seguridad de 256 bits para primera y segunda preimagen, y de 128 bits de resistencia de colisiones debido a el ataque de la paradoja del cumpleaños.

¿Cómo encontrar colisiones en una función hash?

Encontrar colisiones en un hash es más rápido que encontrar preimágenes, toma aproximadamente  operaciones en vez de  para una  con  debido al ataque del cumpleaños:

Computamos  hashes de  mensajes arbitrarios, y guardamos cada par de hash-mensaje en una lista.

Ordenamos la lista según el valor de los hashes con un algoritmo como Quicksort.

Buscamos en la lista dos entradas consecutivas con el mismo hash

Desafortunadamente ese método no es viable para hashes criptográficos seguros porque requiere mucha memoria (la suficiente para almacenar   pares de mensaje-hash), también requeriría  evaluaciones de  y por último el tiempo del algoritmo de ordenación. Este ataque es viable debido a la paradoja del cumpleaños, La cual dictamina que, en una habitación con 23 personas, habrá dos personas con el cumpleaños el mismo día con un 50% de probabilidades (lo cual no es una paradoja, simplemente es poco intuitivo para mucha gente). Para  mensajes con , la probabilidad de que haya al menos una colisión es:

Construcciones de funciones de hash

Para hashear un mensaje , todas las construcciones modernas simplemente dividen  en  bloques, y los procesan de manera secuencial uno por uno usando el mismo algoritmo, actualmente hay principalmente dos construcciones:

La construcción Merkle-Damgård (MD5, SHA-0, SHA-1, SHA-256, SHA-512)

Funciones esponja (SHA-3, BLAKE-2)

La construcción Merkle-Damgård

La mayoría de las funciones de hash estandarizadas hasta el 2010 se basaban la construcción M-D: MD4, MD5, SHA-1, SHA-2 (SHA256 y SHA512), RIPEMD. Esta construcción simplemente divide un Mensaje de  bits en bloques de  bits, y los va procesando tal que:

es una constante llamada IV (construida como un nothing up my sleeve number o número sin nada bajo la manga),  Son los valores cadena y  es el valor del hash final . El tamaño de bloque viene determinado por la construcción concreta al igual que en los cifrados de bloque, por ejemplo, en SHA256 es de 512 bits, y en SHA512 es de 1024 bits.

Las funciones de compresión utilizadas en funciones de hash criptográficas están basadas en  debido a que esta es la forma más simple de construirlas. Esto es debido a que una   no puede tener una colisión al ser biyectiva, por lo que nos aseguramos una buena resistencia a colisiones. La construcción más común es la

construcción de Davies-Meyer:

O definido matemáticamente:

El mensaje  actúa como la clave dentro de la , y  actúa como el bloque de plaintext. Siempre que la  sea segura y suficientemente grande, la función de compresión resultante será resistente a colisiones y a preimágenes.

En caso de que un mensaje  no tenga un tamaño múltiplo del tamaño de bloque de un hash tipo Merkle–Damgård , habrá que usar un padding al igual que en los modos de cifrado de bloques ECB o CBC. Este padding garantiza que dos mensajes distintos den siempre dos hashes diferentes.

Ejercicio:

¿Por qué la construcción de Davies-Meyer definida como   
 sería insegura si quitamos el XOR del final?

Supón que dos mensajes distintos producen una colisión en una construcción Merkle–Damgård con padding adecuado. ¿Podemos obtener de ahí una colisión para la función de compresión subyacente?

En una construcción Merkle–Damgård con salida de  bits, si encontrar una colisión cuesta aproximadamente  ¿cuánto cuesta construir una multicolisión de  mensajes?

Si instanciamos Davies-Meyer usando AES-256 como PRP tal que:

¿Qué nivel de seguridad frente a colisiones podemos esperar? ¿Y frente a preimágenes? ¿Es seguro usar AES como PRP en este caso?

Dado un mensaje desconocido , un adversario conoce  (post_padding), y , ¿con que ventaja podría un adversario calcular ? teniendo en cuenta que  usa una construcción Merkle–Damgård (length extensión attack).

Respuesta:

Sin el XOR final, la función de compresión sería simplemente un cifrado reversible y no tendría el comportamiento unidireccional requerido de una función hash. El XOR, denominado feed-forward, rompe esa reversibilidad directa y convierte el cifrador de bloque en una función de compresión apropiada.

Sí, una colisión en Merkle–Damgård implica necesariamente una colisión en la función de compresión. Esto se cumple cuando se usa un IV fijo y un padding inequívoco que incluye la longitud del mensaje. Precisamente por esta reducción, si la función de compresión es resistente a colisiones, la construcción Merkle–Damgård también lo es.

En Merkle–Damgård construir una multicolisión es mucho más fácil de lo esperado, en lugar de costar  , tan solo cuesta  . Por ejemplo:

Encontramos una colisión  =

Encontramos otra colisión

Construimos 4 mensajes nuevos que sabemos que también colisionan:

Por lo que hemos construido una multicolisión de 4 mensajes a partir de dos colisiones diferentes, si repitiéramos los pasos encontraríamos 8 multicolisiones, luego 16, etc.

La resistencia a preimágenes y a colisiones viene definida por el tamaño de salida  de la PRP utilizada, que en el caso de AES es de 128 bits. Esto nos daría una resistencia a preimágenes de  , y una resistencia a colisiones de  , independientemente del tamaño de clave usada para AES. Una resistencia a colisiones de 64 bits no es suficiente para los estándares modernos, por lo que NO sería seguro utilizar AES-256 como PRP en este caso. Necesitaríamos usar una PRP de por lo menos .

La ventaja es 1, un adversario simplemente tendría que continuar la iteración desde  metiendo los nuevos bloques de  hasta llegar al final y sacar . Esto lo puede hacer sin conocer el valor de . Esto se debe a que la construcción Merkle–Damgård revela el estado del encadenamiento final.

La construcción de función esponja

Las funciones esponja utilizan una permutación en vez de una función de compresión y una PRP. En vez de usar la PRP para mezclar bits del mensaje con el estado interno de la función de hash, las funciones esponja simplemente hacen un XOR.

Las funciones esponja no son solo más simples que la construcción M-D, también son más versátiles. Se pueden usar para crear XOF (funciones de salida extensible), PRGs, DRBGs, cifrados de flujo, PRFs, e incluso cifrados autenticados.

Estándares como el SHA-3 (función hash que utiliza por debajo la permutación Keccak), SHAKE (función de salida extensible hash que utiliza por debajo la permutación Keccak, también llamada XOF), o ASCON (algoritmo de cifrado) utilizan por debajo las funciones esponja. Una función esponja funciona de la siguiente manera:

Se hace un XOR bit a bit del primer bloque de mensaje  con una constante inicial  (La cuál al igual que en M-D es un nothing up my sleeve number). A diferencia de M-D, los bloques en los que se dividen el mensaje, son más pequeños en que tamaño del estado interno.

La permutación  transforma el estado interno en otro valor del mismo tamaño

Se vuelve a realizar un XOR bit a bit de parte del estado interno con el siguiente bloque de  , y se vuelve a aplicar la permutación . Este paso se repite hasta que se consumen todos los bloques del mensaje. Esto se considera la “fase de absorción”.

Después de inyectar todos los mensajes, se aplica  una vez más a el estado interno y se saca un bloque de bits de estado para formar el hash. Si se necesita un hash más largo, se vuelve a aplicar  , y se extrae otro bloque de bits, así hasta que el hash tenga la longitud deseada. Esto se considera la “fase de escurrir”

La seguridad de la función esponja depende del tamaño de su estado interno y el tamaño de bloque utilizado para dividir el mensaje en  bloques de  bits. Si el tamaño de bloque es de  bits, y el tamaño del estado interno es de bits, entonces hay  bits del estado interno que no deben de ser mezclados con el siguiente mensaje, y deben de pasar tal cual a la siguiente permutación. El valor  es la capacidad de la función esponja, y establece el nivel de seguridad de la función esponja en . Por ejemplo, para alcanzar una seguridad de 256 bits con un  de 64 bits, el estado interno debería de tener por lo menos  bits. Al igual que el M-D, el nivel de seguridad también depende de la longitud del hash de salida. Por ello el nivel de seguridad de la función esponja contra ataques de colisiones es el valor más pequeño entre  y .

La permutación  debe de comportarse como una permutación aleatoria sin sesgo estadístico. El padding también es necesario en caso de que el último bloque de mensaje sea menor que .

Ejercicio:

¿Por qué las funciones esponja no mezclan el bloque de mensaje con todo el estado interno, sino solo con los primeros bits?

Queremos diseñar una función esponja con seguridad de 128 bits frente a colisiones y usamos bloques de mensaje de bits. ¿Cuál debe ser como mínimo la capacidad ?¿Cuál será entonces el tamaño mínimo del estado interno ?

¿Qué parámetros debería tener una función esponja con una resistencia a colisiones de 256 bits y un tamaño de bloque  de 1024 bits?

Solución:

Los c bits no se mezclan directamente con el mensaje porque actúan como una zona interna protegida. Esta separación impide que un adversario controle o conozca totalmente el estado interno y es la base de la seguridad frente a colisiones y preimágenes. Si por ejemplo en la fase de escurrir, devolviéramos todos los bits del estado interno, un adversario podría predecir todos los bits generados a futuro, cono solo saber los primeros bits sacados.

será de 256 bits ya que la seguridad de resistencia a colisiones de una función esponja es de  , y queremos 128 bits de seguridad. El tamaño del estado interno por lo tanto será de  bits.

bits, bits, . Con 512 bits de salida de hash.

Ejercicio:

Un proveedor de servicios de almacenamiento ofrece a sus clientes la siguiente prueba de almacenamiento para que los clientes puedan comprobar que el servidor continúa almacenando un mensaje dado por el cliente:

El cliente manda al proveedor un desafío .

El proveedor calcula el hash con SHA-256 tal que , y envía  al cliente.

El cliente calcula , y compara si  para comprobar si el proveedor no ha borrado el mensaje almacenado.

Explica porque el proveedor está estafando al cliente. ¿Hubiera sido posible la estafa si se hubiera usado SHA-3? ¿Con solo SHA-256 como modificarías el protocolo para evitar la estafa al cliente?

Solución:

SHA-256 procesa los datos de forma secuencial con una construcción Merkle–Damgård, por ello el proveedor puede hacer lo siguiente:

Procesar una sola vez todos los bloques de

Guardar únicamente el estado intermedio de SHA-256 junto a la longitud de los datos procesados

Borrar el mensaje

Cuando posteriormente llegue el desafío , el proveedor restaura el estado interno guardado, y continua el cálculo incorporando el desafío , añade el relleno final, y obtiene . Por lo que el proveedor puede responder correctamente sin guardar el mensaje completo. Con SHA-3 el proveedor podría hacer exactamente el mismo ataque guardando el estado intermedio de la función esponja.

Este ataque se solucionaría con algo tan simple como que el cliente pidiera a el proveedor el valor de .

Message Authentication Codes

Hasta ahora nos hemos centrado en la confidencialidad de la información. Ahora vamos a ver como conseguir la autenticidad y la integridad mediante algoritmos MAC.

¿Qué es un código de autenticación de mensaje?

Un algoritmo MAC  es un par de algoritmos eficientes, y  , dónde  es el algoritmo de firma, y  es el algoritmo de verificación. El algoritmo  genera una etiqueta o tag, el algoritmo  la verifica. Este algoritmo siempre debe de cumplir que:

Diremos que un algoritmo MAC tiene un espacio de clave finito  , los mensajes tienen un espacio normalmente infinito , y los tags tienen un espacio finito .

La idea detrás del uso de este algoritmo es:

Es trivial ver que, si el algoritmo MAC es seguro, un adversario “ppt eficiente” no podrá falsificar un tag válido para un mensaje que no haya sido firmado y enviado, si no posee la clave de firma k.

Sabiendo esto, podríamos afirmar que un MAC es seguro si un adversario que puede leer y modificar las comunicaciones, aun así no es capaz de crear un tag válido para un mensaje no firmado previamente m’. Sin embargo, esto no refleja con precisiones el modelo de ataque que suelen tener los adversarios en la vida real, dónde es común que un adversario pueda conseguir firmas de mensajes a su elección. Es por ello que vamos a definir una nueva noción de seguridad: EUF-CMA.

Seguridad EUF-CMA

En el modelo EUF-CMA (Existential Unforgeability under Choosen Message Attack), permitimos que el adversario solicite etiquetas para mensajes arbitrarios  a su elección. Este ataque, permite al adversario recopilar enormes cantidades de pares válidos de mensajes y etiquetas. Es evidente que estamos otorgando al adversario un poder considerable; resulta difícil imaginar que un usuario sea tan imprudente como para firmar mensajes arbitrarios proporcionados por un atacante. No obstante, veremos que los ataques de mensaje elegido se dan en situaciones reales. Nos referimos a los pares mensaje-etiqueta  que el adversario obtiene mediante el ataque de mensaje elegido como pares firmados.

Utilizando el ataque de mensaje elegido, pedimos al atacante que cree una falsificación existencial de MAC. Es decir, el atacante solo tiene que crear un nuevo par válido de mensaje y etiqueta . Por “nuevo” entendemos un par mensaje-etiqueta que sea diferente de todos los pares firmados. El atacante es libre de elegir  arbitrariamente; de hecho,  no tiene por qué tener ningún formato o significado especial y puede ser un revoltijo de bits.

Decimos que un sistema MAC es seguro si ni siquiera un adversario capaz de lanzar un ataque de mensaje elegido puede crear una falsificación existencial. No obstante, como veremos, esta definición conservadora resulta muy natural y nos permite utilizar los MAC para muchas aplicaciones diferentes. Vamos a formalizar esta definición:

Un MAC  , definido matemáticamente sobre    es EUF-CMA seguro sí para “eff”:

El retador escoge una clave uniformemente al azar

El adversario pide al retador los tags de mensaje elegidos, los cuales pertenecen al conjunto de mensajes firmados

El retador calcula los tags de todos los mensajes pedidos por el adversario, y le devuelve a este el resultado

El adversario genera un par  y se lo manda al retador.

El adversario gana el juego si el retador verifica  , y la probabilidad de que esta tupla se verifique tiene una probabilidad no despreciable tal que:

La ventaja del adversario contra el retador vendría definida por:

Si está ventaja es despreciable, podemos afirmar que este es un algoritmo de MAC seguro.

Ataques de replay

Los MAC no son inmunes a los ataques que implican la repetición de identificadores. Por ejemplo, si alguien interceptara las comunicaciones entre dos nodos, podría captura mensajes y posteriormente reenviarlos, de tal manera que al estar ya firmados, el receptor los daría siempre por válidos. Para evitar este tipo de ataques de repetición, los protocolos incluyen un número de mensaje en cada mensaje. Este número se incrementa con cada nuevo mensaje y el MAC lo autentica junto con el mensaje. El destinatario recibe los mensajes numerados 1, 2, 3, 4, y así sucesivamente. Así, si un

atacante intenta enviar de nuevo el mensaje 1, el destinatario se da cuenta de que este mensaje está fuera de orden y de que se trata de una posible repetición del mensaje 1 anterior.

Construyendo MACs a partir de PRFs

Previamente utilizamos PRFs para construir sistemas de cifrado como DES o AES. Una PRF tiene requisitos de seguridad más fuertes que un MAC. Mientras que como hemos mostrado previamente, un algoritmo de MAC es seguro si un adversario no puede generar un tag válido para un mensaje no firmado previamente, o lo que es lo mismo, no puede predecir la salida del algoritmo de MAC para un mensaje  sin saber el valor de la clave usada . Por otro lado, una PRF es segura si un adversario no puede distinguir sus salidas de strings completamente aleatorios sin el valor de la clave . Esto significa que cualquier PRF segura con un tamaño de salida  los bastante grande (en la práctica mayor a ), es también un MAC seguro.

Ejercicio:

Dada una PRF segura  , ¿es la siguiente función una PRF segura? ¿Y un MAC seguro?

Solución:

No es una PRF segura ya que cualquier adversario PPT eficiente podría distinguirla de una función verdaderamente aleatoria con una ventaja no despreciable por el cero del final.

Sin embargo, sería un MAC seguro siempre que  de  sea lo bastante grande ya que un adversario PPT eficiente no sería capaz de predecir una salida de  completa sin tener el valor de la clave usada

En la vida real, la mayoría de los algoritmos MAC estandarizados están construidos de manera que también sean PRFs seguras por conveniencia. Ya que esto significa que un mismo algoritmo lo podemos usar como MAC y como PRF.

Ejercicio:

Dados los siguientes algoritmos MAC definidos como   dónde su clave  es elegida uniformemente al azar de un espacio lo suficientemente grande como para ser considerado seguro. Decir si son seguros según la noción de seguridad EUF-CMA:

Sea una PRF segura:

( significa los últimos 32 bits de la salida)

Sea una PRF segura, y siendo cada mensaje :

Solución:

No es EUF-CMA, el adversario simplemente elige cualquier mensaje  y manda a verificar por el retador la tupla , el retador lo acepta porque la etiqueta válida de todos los mensajes es , ni siquiera le hace falta conocer el oráculo.

La ventaja del adversario es:  .

No es EUF-CMA, el adversario crea un tag para un mensaje no firmado previamente tal que:

El adversario consulta un mensaje , y recibe: , a partir de ahí recupera la clave tal que

El adversario elije cualquier mensaje nuevo  y calcula   .

El par   siempre será aceptado, por lo que  .

Sí es EUF-CMA suponiendo que la PRF segura tiene un . La parte m no revela ningún secreto en el modelo EUF-CMA porque el adversario ya conoce el mensaje que ha elegido.

Para falsificar una etiqueta para un mensaje nuevo el adversario debe producir  , el adversario conoce  pero debe de encontrar  sin poseer , lo cual como es una PRF segura, no puede conseguir con una probabilidad no despreciable, por lo que:  lo cual es una ventaja despreciable.

No es EUF-CMA, si un adversario elige un  , y una etiqueta cualquiera , entonces ventaja del adversario es:  lo cual representa 32 bits de seguridad, que hoy en día puede ser roto por fuerza bruta con cualquier ordenador de sobremesa.

No es EUF-CMA, el adversario pide al oráculo:

Y calcula:  .

Por último, manda al retador:  , dónde  es un mensaje válido porque no ha sido consultado previamente, el retador siempre dará este mensaje como válido, por lo que

Creando algoritmos MAC a partir de funciones de hash

La mayoría de los algoritmos MAC utilizado en la criptografía actual, están construidos sobre primitivas ya existentes, estas son predominantemente funciones de hash con algunos casos en los que se utilizan cifrados de bloque, en esta sección nos enfocaremos en los algoritmos MAC basados en funciones de hash.

¿Cómo creamos un MAC a partir de un hash?

Secret-Prefix construction

La opción más obvia sería simplemente llamar a la función de hash concatenando en el input de esta la clave y el mensaje, tal que: , esta técnica se llama Secret-Prefix construction, y es totalmente insegura para funciones de hash vulnerables a ataques de extensión de longitud (todos los hashes basados en la construcción Merkle-Damgård son vulnerables a este tipo de ataques,).

Un atacante que conozca un   y su tag, puede calcular sin conocer la clave  usada, un tag para un mensaje extendido:

Esto es posible porque el valor  revela el estado interno del hash, un atacante puede usarlo como estado inicial y continuar procesando x, solo necesita estimar la longitud en bits de  para poder calcular correctamente el padding.

Adicionalmente, si el algoritmo MAC permite claves de distintas longitudes, también se puede atacar la construcción fácilmente. Por ejemplo, estas tuplas de clave-mensaje darán el mismo tag:

,

La conclusión es que generalmente esta construcción por si sola, no sirve para crear un MAC seguro a partir de un hash seguro.

Secret-Suffix construction

Si simplemente hacemos , aumentaremos la seguridad enormemente respecto de la Secret-Prefix construction, el MAC resultante ya no será inseguro incluso si el hash subyacente es vulnerable ataques de extensión de longitud.

Existe un ataque que rompe la seguridad EUF-CMA de la construcción Secret-Suffix si la función de hash subyacente no tiene una buena resistencia a colisiones. Este ataque funciona tal que:

El adversario encuentra una colisión para dos mensajes  y

El adversario consulta el oráculo el tag de  y obtiene

El adversario manda el desafío a el retador  para que este lo verifique, el retador siempre lo dará por correcto, creando una falsificación exitosamente.

Afortunadamente en la práctica, siempre que se usa esta construcción, se usa con una función de hash resistente a colisiones.

HMAC

La construcción HMAC (Hash-based Message Authentication Code) te permite crear un MAC seguro a partir de una función de hash siempre que la función hash interna sea resistente a colisiones, pero incluso si ese no es el caso, aun así, sigue siendo segura si la función hash utiliza internamente una función de compresión que actúe como una PRF.

HMAC calcula un tag a partir de una función de hash  tal que:

Tanto la clave  como el tag  son de tamaño variable, la clave puede tener tamaño de cero a infinito, y el tag puede tener de 0 a el tamaño de salida de la función hash subyacente. La seguridad de la construcción en bits será el valor menor de entre la longitud de la clave en bits, y la longitud del tag en bits.

ipad es el string hexadecimal 3636363, y opad es el string hexadecimal 5c5c5c….5c, ambos tienes la misma longitud que el tamaño de bloque interno de la función de hash utilizada. HMAC siempre va acompañado del nombre de la función hash subyacente, por ejemplo: HMAC-SHA256, HMAC-SHA512, etc.

Ha día de hoy HMAC con SHA-256/512 es el algoritmo MAC más utilizado, está estandarizado en muchos estándares criptográficos, no se conoce ningún ataque eficiente contra la construcción (con una longitud de clave y de tag con un nivel de seguridad adecuado), es fácil de implementar de forma segura, es resistente de forma nativa a ataques de side-channel y es muy rápido en la mayoría de los procesadores modernos.

La longitud de clave empleada hoy en día en la mayoría de los protocolos que usan HMAC es de 256 bits, lo cual es suficiente como para ser seguro incluso contra un adversario cuántico. El tag debe ser del máximo tamaño posible, siendo el mínimo recomendable de 128 bits.

HMAC-SHA256/512 también cumple las nociones de seguridad de una PRF si se parametriza adecuadamente, y puede utilizarse como PRF cuándo sea necesario.

CBC-MAC y CMAC

Como hemos visto en este capítulo, muchas funciones de hash utilizan una PRP de tamaño de entrada y salida  lo suficientemente grande, aprovechando la propiedad de que una PRP no tiene colisiones de salida, para construir una función de compresión gracias a la construcción de Davies-Meyer. En otras palabras, es una PRP dentro de una función de compresión, dentro de la construcción de Merkle–Damgård, dentro de la construcción de HMAC, por lo que ¿Por qué no utilizar una PRP para construir directamente un MAC?

CBC-MAC

CBC-MAC es muy simple, para calcular un tag  de un mensaje  , simplemente utilizamos una PRP en modo CBC con un IV inicial a todo cero, y descartamos todos los bloques de texto cifrado excepto el último, tal que:

CBC-MAC es increíblemente fácil de atacar en el modelo EUF-CMA en el caso de que autentique mensajes de longitud variable. (Preguntar por el ataque obvio)

El ataque a CBC-MAC para mensajes de longitud variable funciona así:

El adversario pide al oráculo los tags  de dos mensajes arbitrarios .

El adversario calcula un tercer mensaje

El adversario manda a verificar la tupla , la cual será verificada por el retador el 100% de las veces, por lo que

Como podemos ver, es trivial para un adversario falsificar un tag para un mensaje que no ha sido enviado previamente al oráculo EUF-CMA.

Este ataque funciona porque cuando el retador calcula el tag de , primero calcula  , y luego calcula . Por lo que siempre un adversario puede crear una tupla válida  para un mensaje no procesado previamente, dadas dos tuplas de .

CMAC

CMAC arregla el problema de CBC-MAC, para ello procesa el último bloque con una clave diferente a los bloques previos, para ello, a partir de  , se derivan  . Todos los bloques se utilizan usando  menos el último que previamente ha hacer , se inserta  o  según si se necesita padding o no, mediante un XOR bit a bit.

CMAC cuando la longitud del mensaje es múltiplo de el tamaño de bloque de la PRP:

CMAC cuando la longitud del mensaje NO es múltiplo del tamaño de bloque de la PRP:

A diferencia del modo CBC de cifra, CMAC no toma un IV como parámetro, y es totalmente determinista, lo cual esta bien para un algoritmo de MAC, y nos quita el peso de la gestión de un IV.

CMAC en la práctica, casi siempre se usa con AES. Aunque teóricamente se puede usar con cualquier cifrado de bloque haciendo los ajustes precisos.

Diseños de algoritmos MAC especializados

KMAC

KMAC, o Keccak Message Authentication Code, es una construcción MAC basada en Keccak, la misma función esponja utilizada por SHA-3. En lugar de aplicar una construcción externa como HMAC sobre una función de hash, KMAC introduce directamente la clave, el mensaje y una cadena opcional de personalización dentro de una instancia de cSHAKE. Existen dos variantes principales, KMAC128 y KMAC256, que ofrecen aproximadamente 128 y 256 bits de seguridad respectivamente.

Una diferencia importante respecto de HMAC es que KMAC puede producir tags de longitud arbitraria, ya que está construido sobre una función de salida extensible. También proporciona separación de dominios y permite incluir una cadena de personalización para distinguir diferentes protocolos o usos de una misma clave. KMAC no requiere utilizar HMAC-SHA3, y generalmente debe preferirse cuando se quiere construir un MAC utilizando la familia SHA-3, ya que aprovecha directamente las propiedades de la construcción esponja.

Poly1305

Poly1305 es un MAC diseñado para ofrecer un rendimiento muy alto mediante operaciones aritméticas sobre el número primo . El mensaje se divide en bloques, estos bloques se interpretan como números y se procesan mediante la evaluación de un polinomio cuya variable forma parte de la clave secreta. El resultado final se reduce módulo y se combina con una segunda parte de la clave para producir un tag de 128 bits.

La clave empleada directamente por Poly1305 debe ser de un solo uso. Si se utiliza la misma clave para autenticar varios mensajes, un adversario puede obtener relaciones algebraicas entre los tags y llegar a construir falsificaciones. Por este motivo, Poly1305 normalmente se combina con un cifrado como ChaCha20, que deriva una clave diferente para cada nonce. Esta combinación da lugar a ChaCha20-Poly1305, una construcción AEAD muy rápida y ampliamente utilizada en TLS 1.3. En este contexto, reutilizar un nonce con la misma clave principal rompe las garantías de seguridad tanto del cifrado como del MAC.

SipHash

SipHash es una familia de PRFs que también puede utilizarse como MAC y está específicamente optimizada para autenticar mensajes cortos. Su diseño utiliza operaciones sencillas sobre palabras de 64 bits, principalmente sumas, rotaciones y operaciones XOR (red ARX). La variante más conocida es SipHash-2-4, que aplica dos rondas de procesamiento por cada bloque del mensaje y cuatro rondas adicionales antes de producir el resultado.

SipHash se utiliza principalmente para proteger tablas hash frente a ataques de denegación de servicio basados en colisiones escogidas por el adversario. No suele ser la opción adecuada para autenticar grandes volúmenes de datos, donde Poly1305, KMAC o HMAC pueden resultar más convenientes. Además, la versión más habitual genera un tag de 64 bits, una longitud demasiado pequeña para muchos protocolos criptográficos generales cuando se permite un gran número de intentos de verificación. Por lo tanto, SipHash es especialmente útil como función hash con clave para entradas pequeñas, pero no debe considerarse un sustituto universal de HMAC, CMAC o Poly1305.

GMAC

GMAC es un algoritmo MAC construido a partir de un cifrado de bloque, normalmente AES, y corresponde a la función de autenticación del modo GCM cuando no se cifra ningún mensaje. Para calcular el tag, GMAC combina una clave secreta con un nonce único y procesa los datos mediante una función de hashing universal llamada GHASH, que permite trabajar con los bloques en paralelo. A diferencia de HMAC y CMAC, GMAC no es determinista, ya que requiere un nonce que nunca debe repetirse con una misma clave: reutilizarlo puede revelar información sobre la clave interna de autenticación y permitir la falsificación de tags. GMAC ofrece un rendimiento muy elevado, especialmente en procesadores con aceleración para AES y operaciones en campos binarios, pero su seguridad depende estrictamente de una correcta gestión de los nonces.

Ejercicio: Una entidad financiera dispone de dos entidades, un emisor y un receptor. Ambos comparten previamente una clave secreta . Para autenticar los mensajes, el emisor calcula el MAC tag de el mensaje con CMAC, y , y el receptor posteriormente los verifica con CMAC, y . El emisor emite transacciones con este formato:

ID cuenta bancaria del emisor

Dinero enviado

Cuenta destinataria del dinero enviado

Número de secuencia

Mac_tag

El receptor recibe la transacción, verifica el número de secuencia, el Mac_tag, y si todo va correcto, hace la transacción.

El receptor ha contratado un supuesto ingeniero senior, el cual ha escrito el siguiente código para verificar las transacciones:

Explica porque el emisor ha acabado con 0 euros en la cuenta. Y el receptor con una denuncia por negligencia.

9.Cifrado autenticado

Hasta ahora hemos estudiado cómo los cifrados de flujo y los cifrados de bloque permiten proporcionar confidencialidad a la información. También hemos visto cómo los algoritmos de tipo MAC (Message Authentication Code) permiten garantizar la autenticidad y la integridad de un mensaje.

En este capítulo aprenderemos a construir cifrados autenticados (authenticated encryption), mecanismos criptográficos que combinan ambas propiedades y proporcionan simultáneamente confidencialidad, integridad y autenticidad sobre los datos protegidos. Analizaremos los distintos enfoques para combinar cifrado y autenticación, así como las ventajas de emplear esquemas diseñados específicamente para este propósito.

Finalmente, veremos cómo los cifrados autenticados permiten alcanzar nociones de seguridad más fuertes, en particular la seguridad frente a ataques de texto cifrado elegido (IND-CCA), una de las propiedades más importantes de los sistemas criptográficos modernos.

Cifrado autenticado combinando un MAC y un cifrado

Sea   un cifrado IND-CPA seguro, y  un algoritmo MAC EUF-CMA seguro, podemos construir automáticamente un cifrado autenticado IND-CCA seguro. Para ello hay varias opciones:

MAC and Encrypt:

MAC then Encrypt:

ç

Encrypt then MAC:

El cifrado y el MAC elegidos deben de tener seguridad IND-CPA y EUF-CMA respectivamente, adicionalmente la clave usada para el cifrado y para el MAC deben de ser dos claves independientes (normalmente las dos claves se derivan de una misma clave con una función de derivación de claves en la práctica). Si el MAC devuelve un error de integridad, no se devolverá el texto claro.

Ejercicio: Analiza las propiedades de cada una de las tres combinaciones de cifrado y MAC vistas previamente, ¿Cuál crees que es la más segura?

Respuesta:

Encrypt and MAC: Esta composición se considera generalmente la menos segura de las tres. La seguridad de un MAC solo exige, por lo común, que sea EUF-CMA, lo que garantiza autenticidad, pero no que sus etiquetas oculten información sobre los mensajes. Si el MAC no es una PRF, la etiqueta podría filtrar información sobre el texto plano.

Además, como el MAC se calcula directamente sobre el mensaje, dos cifrados del mismo texto plano producirán la misma etiqueta si el MAC es determinista, aunque se hayan utilizado IV diferentes y los textos cifrados resultantes sean distintos. Un adversario podría aprovechar esta igualdad para reconocer mensajes repetidos y distinguirlos en el juego IND-CPA, rompiendo así la confidencialidad del esquema combinado. (Esto se arregla calculando el MAC sobre el IV también, tal que:

También pueden producirse errores de implementación, como no proteger el IV. Si el IV queda fuera del ámbito autenticado, un adversario podría modificarlo sin invalidar la etiqueta, lo que rompería la integridad y permitiría ataques de maleabilidad, aunque no implique necesariamente una ruptura de IND-CPA.

Adicionalmente es conveniente verificar la integridad del mensaje recibido antes de descifrar el ciphertext dentro de la aplicación, ya que esto evita algunos ataques no relacionados con la criptografía que aprovechan el momento en el que el texto plano corrompido está siendo verificado.

Pese a estas limitaciones, algunos sistemas siguen utilizando esta composición con MAC seguros que se comportan como PRF, como HMAC.

MAC then Encrypt: Al igual que en Encrypt-and-MAC, en esta construcción el receptor debe descifrar el texto cifrado antes de poder verificar su integridad y autenticidad. Esto puede provocar que un texto plano manipulado permanezca temporalmente en memoria o sea procesado antes de que se detecte que la verificación del MAC ha fallado. Por ello, la implementación debe asegurarse de no utilizar ni exponer el texto plano hasta que la etiqueta haya sido validada correctamente.

No obstante, MAC-then-Encrypt ofrece una ventaja frente a Encrypt-and-MAC: la etiqueta de autenticación se cifra junto con el mensaje y, por tanto, no queda visible para el atacante. De este modo, se evita que la etiqueta pueda revelar información sobre el texto plano, especialmente cuando el MAC es determinista, o que pueda utilizarse directamente para distinguir mensajes o facilitar ataques destinados a recuperar información sobre ellos.

Aun así, ocultar la etiqueta no garantiza por sí solo la seguridad del esquema. Si el cifrado permite modificar los textos cifrados de forma controlada o si el receptor revela diferencias entre errores de descifrado, formato y autenticación, la construcción puede ser vulnerable a ataques de texto cifrado elegido, como los ataques de oráculo de padding.

Ejemplo de código vulnerable en MAC then Encrypt:

Encrypt then MAC: Este es el método más seguro, y el que se debe de utilizar siempre que combinemos un MAC y un cifrado. La mayor ventaja de este método es que el tag no revela nada del texto plano ya que se calcula sobre el texto cifrado, y al mismo tiempo el texto cifrado no llega a descifrarse si hay cualquier vulneración de su integridad. Por lo que un atacante debe de vulnerar primero la propiedad de seguridad de EUF-CMA del MAC, antes de poder atacar al cifrado intentando hacer ataques activos.

Hoy en día se utiliza en la mayoría de los protocolos de comunicación que combinan un cifrado y un MAC, y bien implementado, es igual o más seguro que cualquier cifrado autenticado.

Históricamente se ha utilizado con AES-CBC y HMAC-SHA256, pero se puede usar cualquier cifrado IND-CPA seguro y cualquier MAC EUF-CMA seguro siempre que el tamaño de clave sea suficiente como para hacer los ataques por fuerza bruta inviables ( bits).

¿Qué es un cifrado autenticado?

El cifrado autenticado proporciona simultáneamente confidencialidad, integridad y autenticidad mediante una única construcción. El algoritmo devuelve un texto cifrado junto con un tag que permite detectar modificaciones. Además, suele ofrecer mayor eficiencia y reduce los errores de diseño asociados a la combinación manual de un cifrado y un MAC.

Un cifrado autenticado , está definido matemáticamente sobre   siendo  todo el conjunto de claves posibles,  todo el conjunto de plaintexts posibles (texto en claro),  todo el conjunto de ciphertexts posibles (textos cifrados),  el conjunto de nonces, y  el conjunto de tags. está compuesto por un par de algoritmos eficientes  tal que:

Desde el punto de vista de la seguridad, un esquema de cifrado autenticado ofrece mayores garantías que un cifrado convencional, ya que proporciona simultáneamente confidencialidad, integridad y autenticidad. Durante el descifrado, el texto plano solo debe entregarse o procesarse si la etiqueta de autenticación es válida. Si la verificación falla, el ciphertext se rechaza sin revelar su contenido.

Esta propiedad impide que un atacante modifique textos cifrados y obtenga información útil sobre los mensajes resultantes mediante consultas de descifrado. Por tanto, un esquema de cifrado autenticado correctamente diseñado e implementado puede proporcionar seguridad frente a ataques de texto cifrado elegido, es decir, seguridad IND-CCA. No obstante, esta garantía depende de que se cumplan las condiciones particulares del esquema, como la correcta gestión de los nonces, la autenticación de todos los datos relevantes y la ausencia de filtraciones a través de mensajes de error o canales laterales.

Cifrado autenticado con datos asociados

En muchos casos de uso reales, no es necesario cifrar todos los elementos de un mensaje. Por ejemplo, puede ser necesario cifrar y autenticar el payload, ya que contiene la información sensible, pero mantener visibles ciertas cabeceras de red que proporcionan los datos necesarios para enrutar el paquete hasta su destino. Aunque estas cabeceras no se cifren, sí deben autenticarse para impedir que un atacante pueda modificarlas sin que el receptor lo detecte.

Para cubrir esta necesidad se utilizan los esquemas AEAD (Authenticated Encryption with Associated Data). Estos permiten cifrar y autenticar una parte del mensaje, mientras que los datos asociados permanecen en claro, pero también quedan protegidos frente a modificaciones. De esta forma, el receptor puede comprobar la integridad y autenticidad tanto del contenido cifrado como de la información adicional no confidencial.

A diferencia de un cifrado autenticado simple, se definen sobre  dónde  es el espacio referente a los datos asociados, dónde:

(Se que la cosa se ha puesto bastante liosa, pero os prometo que de aquí no se complica mucho más en criptografía simétrica).

Si una persona que no posee la clave modifica el texto cifrado o los datos asociados, la operación de autenticación fallará. Asimismo, no es posible descifrar y autenticar el texto cifrado sin disponer de los datos asociados, ni autenticar estos últimos sin el texto cifrado. Esto significa que el cifrado AEAD vincula criptográficamente la integridad de la tupla formada por el texto cifrado y los datos asociados.

Además, los esquemas AEAD son muy flexibles. Si se introducen datos asociados vacíos, el esquema se comporta como un cifrado autenticado convencional (AE), ya que cifra y autentica únicamente el texto en claro. Por el contrario, si se introduce un texto en claro vacío, el esquema se comporta como un código de autenticación de mensajes (MAC), autenticando únicamente los datos asociados.

Debido a la seguridad IND-CCA que brindan los AEAD, y la flexibilidad para comportarse como un AE, un MAC, o un AEAD según lo necesitado y la capacidad de autenticar conjuntamente datos asociados y textos planos, los cifrados AEAD hoy en día son el estándar para los cifrados autenticados.

Ejercicio: Sea  un cifrado autenticado IND-CCA seguro, demuestra si los siguientes cifrados derivados son IND-CCA:

Ejercicio: Sea  un cifrado de bloque en modo CTR IND-CPA seguro, y  una función de hash resistente a colisiones, ¿Es el siguiente cifrado IND-CCA seguro?

¿Hubiera sido seguro el esquema si hubiéramos usado CBC en vez de CTR?

Solución:

Un adversario “eficiente ppt”  gana el juego IND-CCA tal que:

elige dos textos planos distintos  y manda el desafío  , el retador elige  y devuelve .

manda como consulta de descifrado a el oráculo el par  la cual es una consulta válida en el modelo IND-CCA porque . El retador devuelve .

Sí  el retador devuelve , en otro caso devuelve

Tanto como si  como si , tenemos que:

lo cual significa que el adversario siempre gana, y por ello el cifrado autenticado no es IND-CCA

Supongamos que  conserva  , pero modifica  , al descifrar, como , el resultado siempre sería , lo mismo sucede con , por lo que estas consultas no servirían de nada a un adversario.

Si intercambiamos los componentes , como  , en el modelo IND-CCA,  no será una consulta válida.

El resto de las consultas válidas no dan ninguna información que permita ganar el juego IND-CCA. Por lo que el esquema es seguro en el modelo IND-CCA.

Solución:

Recordamos que en CTR  , y que

Un adversario “eficiente ppt”   gana el juego IND-CCA tal que:

elige dos mensajes cualesquiera  dónde  , y los manda como desafío al retador.

El retador elige un bit secreto  y devuelve , y el vector de inicialización

calcula ,  y extrae el  hipotético

elige otro mensaje arbitrario  de la misma longitud , calcula , y crea el criptograma artificial

consulta el oráculo de descifrado de IND-CCA para , el cual es una consulta válida ya que , si el resultado del oráculo es , devuelve , en otro caso devuelve .

Tanto como si  como si , tenemos que:

lo cual significa que el adversario siempre gana, y por ello el cifrado autenticado  no es IND-CCA.

GCM:

GCM, o Galois/Counter Mode, es uno de los modos de cifrado autenticado más extendidos. Proporciona confidencialidad mediante un cifrado de bloques en modo CTR y garantiza la integridad y autenticidad de los datos mediante GHASH, una función de hash universal basada en multiplicaciones en el campo finito . Aunque GCM puede emplearse con cualquier cifrado de bloques cuyo tamaño de bloque sea de 128 bits, su combinación habitual y estandarizada en el SP 800-38D es AES-GCM con IVs de 12 bytes.

GCM funciona de la siguiente manera (No asustarse):

Este diagrama representa el funcionamiento de GCM aplicado a dos bloques de datos asociados de 128 bits y a tres bloques de texto en claro, también de 128 bits. La subclave de autenticación  se deriva de la clave de cifrado original mediante el cifrado de un bloque de 128 bits compuesto íntegramente por ceros. A continuación, los bloques de datos asociados y los bloques de texto cifrado se procesan mediante GHASH, combinándolos sucesivamente con operaciones XOR y multiplicaciones en el campo finito . Al final se incorpora un bloque adicional de 128 bits que contiene, codificadas como enteros de 64 bits en formato big-endian, las longitudes en bits de los datos asociados y del texto cifrado. Como GHASH es una función lineal, lo que contribuye a su elevada eficiencia, su resultado se protege mediante una máscara secreta obtenida al cifrar el bloque contador inicial ​. Finalmente, ambos valores se combinan mediante una operación XOR para producir la etiqueta de autenticación, que puede tener una longitud de hasta 128 bits.

GHASH tiene un problema, y es que es subóptimo ya que se tarda más en hacer una operación de GHASH que una de AES, por lo que acaba siendo cuello de botella respecto de la velocidad del algoritmo. Además, al estar basado en CTR, hereda las mismas vulnerabilidades de este.

Ejercicio:

¿Es GCM paralelizable?

¿Es GCM con IV implementado como contador IND-CCA?

¿Es GCM con IV aleatorio NM-CPA?

¿Es GCM con IV constante OW-COA?

¿Qué pasaría sí devolviéramos el tag sin hacer el XOR con la máscara del final?

¿Es GMAC con IV constante EUF-CMA?

¿Qué pasaría si no metiéramos la longitud de los datos asociados y de los datos cifrados en el GHASH?

¿Cada cuantos mensajes cifrados hay que cambiar la clave si gestionamos el IV como un valor aleatorio? ¿Y cómo un contador?

¿Qué pasaría si por casualidad ? ¿Y si ?

Soluciones:

Sí, es muy paralelizable, y eso es parte de por lo que es tan popular. El cifrado en modo contador es fácilmente paralelizable como se vio previamente. Y el GHASH al ser una función lineal, nos permite paralelizar GMAC también. Sí desarrollamos la expresión:

Como los Valores de las potencias de  las podemos calcular, y los valores de  los tenemos, podemos calcular de forma paralela los valores de la multiplicación en , y luego recombinarlos todos mediante un XOR.

AES-GCM es IND-CCA (como AEAD) bajo el supuesto de nonces/IVs únicos. Un IV implementado mediante un contador garantiza esa unicidad y, por tanto, mantiene las pruebas de seguridad.

Sí, bajo la hipótesis de que no se produzcan colisiones de IVs.

No, por exactamente el mismo motivo que el modo CTR.

Si en GCM devolviéramos directamente el resultado de GHASH sin hacer el xor del final con la máscara , el tag sería  , y quedaría expuesto el valor de autenticación algebraico. Como GHASH es lineal sobre un campo finito, un atacante podría usar varios pares mensaje-tag para sacar la subclave  mediante algebra lineal, y después fabricar tags válidos para mensajes modificados.

Al reutilizar el IV con la misma clave, se repite el valor de la máscara que aplicamos a el GHASH al final. Comparando etiquetas de mensajes elegidos, el adversario puede calcular

Como GHASH es totalmente lineal, el valor nos permite recuperar la clave , y realizar cualquier falsificación.

Distintas concatenaciones podrían producir exactamente la misma entrada a autenticar, ya que no quedaría delimitado dónde terminan los datos asociados, y dónde empieza el texto cifrado, especialmente debido a el relleno con ceros para bloques incompletos. Por ejemplo, ciertos mensajes con ceros al final se volverían indistinguibles de sus versiones rellenadas. Esto permitiría reutilizar un tag válido para autenticar un mensaje que previamente no ha sido firmado, rompiendo la noción de seguridad EUF-CMA de GMAC.

Con  mensajes, la probabilidad de colisión de IV ya es de más de 0,5 (paradoja del cumpleaños), el NIST recomienda  mensajes como máximo. Si es un contador aleatorio, teóricamente podríamos cifrar mensajes hasta agotar el contador, pero se recomienda cambiar la clave antes.

Si  es 128 bits a 0, todos los mensajes tendrán exactamente el mismo tag de autenticación independientemente de .

Si  es 128 bits a 1, el tag será un xor de todos los bloques de texto cifrado y datos asociados, por lo que,aunque reordenemos los bloques, dará el mismo tag, rompiendo la propiedad de no maleabilidad del cifrado.

Por ello H se debe de comprobar antes de ser utilizado en GCM.

Nota: AES-256-GCM no ofrece uniformemente 256 bits de seguridad para todas sus propiedades. AES-256 tiene una clave de 256 bits por lo que la recuperación por fuerza bruta tiene un coste ideal del orden de . Sin embargo, GCM utiliza tags de como máximo 128 bits. Por lo que tras  intentos, la probabilidad idealizada de éxito es aproximadamente  . Esta es una limitación de autenticidad. Adicionalmente y tal y como se ha visto en los ejercicios anteriores, reusar un IV con una misma clave en AES-GCM es absolutamente catastrófico, ya que no solo permite recuperar el flujo de clave y los plaintexts de los ciphertexts dónde ha habido la colisión. Si no que además te permite recuperar la clave de autenticación  y falsificar los mensajes que tu desees, lo cual es incluso peor que perder la confidencialidad.

CCM

CCM (Counter with CBC-MAC) es un modo de operación de tipo AEAD que proporciona simultáneamente confidencialidad, integridad y autenticidad de los datos. Para ello combina el modo CTR (Counter Mode), encargado del cifrado del plaintext, con CBC-MAC (Cipher Block Chaining Message Authentication Code), utilizado para autenticar tanto el mensaje como los datos asociados (AAD). CCM requiere que el algoritmo de cifrado de bloque subyacente disponga de un tamaño de bloque de al menos 128 bits. En la práctica, casi siempre se implementa utilizando AES, dando lugar al ampliamente utilizado AES-CCM. Este modo fue estandarizado por el NIST en la especificación SP 800-38C y se utiliza en numerosos protocolos de comunicaciones y dispositivos embebidos. Funciona de la siguiente manera:

El valor  es una flag de 1 byte utilizada para indicar que tamaño tiene el IV y que tamaño tiene el contador, ya que en CCM el IV puede ser de tamaño variable entre 7 y 13 bytes. El Bloque  sirve como punto de entrada al CBC-MAC. Su función es indicar todos los parámetros relevantes de la operación para que queden autenticados, este bloque es muy importante porque arregla ciertas vulnerabilidades de CBC-MAC al autenticar también el IV utilizado, la longitud real del mensaje, la presencia de AAD, el tamaño del tag, etc. Su disposición es la siguiente:

Dónde Flags codifica datos como si hay datos asociados, el tamaño del nonce, del tag, etc. Nonce es el IV elegido, y L es la longitud del texto plano en bytes codificada en big-endian, nótese que cuánto mayor es el IV, menor es el tamaño en bytes del campo para codificar la longitud en bytes.

AES-CCM es especialmente popular en entornos con recursos limitados, como dispositivos IoT y redes inalámbricas, donde destaca por su simplicidad de implementación al basarse únicamente en operaciones AES. Por este motivo ha sido adoptado en estándares como IEEE 802.11i (WPA2), Bluetooth Low Energy (BLE) y otros protocolos de comunicaciones seguras. CCM sigue siendo una opción muy utilizada cuando se prioriza la compatibilidad, la simplicidad de implementación o la disponibilidad de aceleración hardware para AES. Su principal ventaja es que utiliza exclusivamente primitivas criptográficas basadas en AES, evitando la necesidad de algoritmos adicionales para el cálculo de la autenticación.

Ejercicio:

¿Es CCM paralelizable?

¿Qué tipo de combinación de cifrado y MAC es CCM?

¿Es CCM IND-CPA si se utiliza con un IV fijo? ¿Y OW-COA?

Hemos instanciado CCM con AES-256 y IVs de 13 bytes de tamaño. ¿Cuál será la longitud máxima de mensaje en bytes que podemos cifrar de forma segura?

Hemos instanciado CCM con AES-256 y IVs de 7 bytes de tamaño, los IVs los generaremos de forma uniformemente aleatoria. ¿Cuál es el número máximo de mensajes que podemos cifrar para una clave de forma segura? (Digamos que la probabilidad de colisión de IVs sea menor que )

SI usamos solo la parte de datos asociados, y fijamos el IV a un valor fijo, ¿Es el MAC resultante es EUF-CMA?

¿Qué seguridad contra falsificación directa en bits ofrece CCM-AES256 con etiquetas de 16 bytes?

Soluciones:

CCM es paralelizable parcialmente, la parte de CTR se puede paralelizar, pero la parte de CBC-MAC al igual que el modo CBC de cifra no se puede paralelizar. Por lo que, aunque paralelices CTR, habrá un cuello de botella por lo que tarde en calcular CBC-MAC de forma secuencial.

CCM es una construcción tipo MAC then Encrypt. Ya que el MAC se calcula sobre el plaintext, y luego este se cifra.

No es ni IND-CPA ni OW-COA debido a las vulnerabilidades heredadas del modo CTR (

Esta es una pregunta trampa. Como el Flag  es 1 byte, y el IV son 13 bytes, uno pensaría que, ya que la entrada al cifrado de bloque AES es de 16 bytes, tendríamos  bytes para representar el contador por bloque, como cada bloque son 16 bytes, tendríamos un máximo de  bytes.

El problema es que CCM tiene un límite más estricto a la longitud del plaintext definido por la codificación del bloque inicial del CBC-MAC , dónde tal y como se muestra arriba, si la longitud del IV es de 13 bytes,  tendrá 2 bytes, por lo que solo podremos codificar un máximo de  bytes de longitud. Por ello la longitud máxima del texto a cifrar será de  bytes.

Con un espacio de IVs tan pequeño (n = 56 bits), y además teniendo limitadas las probabilidades a , tendremos que si  es el número de IVs generados, la probabilidad de colisión viene dada por la paradoja del cumpleaños, y debe de ser cualquier  que cumpla que  . Si resolvemos, tenemos que:  por lo que tendremos que cambiar la clave antes de  mensajes cifrados. Con un espacio de IVs tan pequeño, convendría gestionarlo como un contador determinista.

Sí, si CCM se usa exclusivamente con texto plano vacío, los datos se introducen siempre como AAD, el IV permanece fijo, los parámetros no cambian y la clave no se reutiliza para otros usos, el tag resultante puede considerarse EUF-CMA: el formato de CCM codifica el AAD de forma no ambigua y el enmascaramiento final es constante, por lo que no facilita falsificaciones. Sin embargo, esta garantía corresponde a una construcción MAC restringida y analizada por separado.

Tendrá 128 bits de seguridad para etiquetas de 16 bytes.

EAX

El modo EAX (Encrypt then authenticate then translate) es un modo AEAD que combina CTR para cifrar el mensaje con CMAC para autenticar el IV, los datos asociados y el texto cifrado. Cada elemento se autentica en un dominio diferente y las tres etiquetas resultantes se combinan mediante XOR para obtener la etiqueta final. El nonce debe ser único para cada operación realizada con una misma clave, al igual que en GCM y CCM. Puede utilizar cualquier cifrado de bloque para instanciarse mientras sea un cifrado de bloque seguro. Funciona de la siguiente manera:

EAX permite el uso de IVs de longitud arbitraria, además si los datos asociados  se repiten para varios mensajes, puedes pre-calcular el tag de autenticación de los datos asociados , lo cual agiliza el proceso de cifrado y descifrado. Adicionalmente tiene todas las ventajas de CTR, y las de CMAC, un MAC que funciona como una PRF cuya seguridad está ampliamente probada.

EAX no se usa tan ampliamente como CCM y GCM principalmente porque no fue adoptado como estándar NIST, tiene menos soporte en protocolos, bibliotecas y hardware, y normalmente no ofrece una ventaja decisiva de rendimiento: al igual que CCM, requiere dos tratamientos criptográficos por bloque, mientras que GCM permite mayor paralelización y alcanza velocidades superiores con la aceleración disponible en procesadores modernos. CCM, por su parte, ya está consolidado en numerosos estándares y dispositivos embebidos. Aunque EAX aporta ventajas técnicas, como procesamiento online, nonces de longitud flexible y un diseño basado únicamente en AES-CTR y CMAC, estas ventajas rara vez compensan la mayor interoperabilidad, certificación y optimización práctica de CCM y, especialmente, de GCM.

CHACHA20-POLY1305

ChaCha20-Poly1305, como indica su nombre, está compuesto por dos algoritmos diseñados por el matemático y criptógrafo Daniel J. Bernstein: ChaCha20, que proporciona el cifrado, y Poly1305, que proporciona la autenticación. Se trata de un esquema Encrypt-then-MAC, en el que primero se cifra el mensaje con ChaCha20 y posteriormente se calcula un código de autenticación (MAC) utilizando Poly1305. Una característica particular de Poly1305 es que requiere una clave distinta para cada MAC calculado, lo que se conoce como un one-time MAC. Para resolver este requisito, ChaCha20 se utiliza también para derivar una clave de un solo uso a partir de la clave secreta principal y del nonce empleado en la operación. Funciona tal que:

Desde el punto de vista de la seguridad, ChaCha20-Poly1305 comparte una limitación importante con AES-GCM: la reutilización de un nonce (IV) con la misma clave tiene consecuencias catastróficas. Si se cifra más de un mensaje utilizando la misma combinación de clave y nonce, un atacante puede obtener información sobre los textos originales e incluso comprometer la autenticidad de las comunicaciones. Por ello, garantizar la unicidad del nonce es un requisito fundamental para la seguridad del esquema.

La principal ventaja de ChaCha20-Poly1305 es su excelente rendimiento en software debido a la red ARX interna y su alta resistencia a ataques de canal lateral. Durante años ha sido considerado uno de los algoritmos AEAD más rápidos y eficientes en plataformas sin aceleración criptográfica específica, superando habitualmente a modos como AES-GCM o AES-CCM. Sin embargo, en los sistemas modernos que incorporan instrucciones hardware especializadas para AES y GCM (como AES-NI y PCLMULQDQ en procesadores x86), AES-GCM suele ofrecer un rendimiento superior, por lo que hoy en día ambos algoritmos conviven y su elección depende en gran medida de las características del hardware disponible.

Conclusión

Los cifrados AEAD representan, en buena medida, la máxima expresión de la criptografía simétrica moderna, ya que proporcionan seguridad IND-CCA y reúnen las principales propiedades que esperamos de un esquema de cifrado: confidencialidad, integridad y autenticidad. Podríamos seguir hablando de otros cifrados autenticados y de sus interesantes características, como OCB, uno de los diseños más rápidos; SIV, que mantiene importantes garantías de seguridad incluso cuando se utiliza incorrectamente el IV; KWP, empleado en módulos criptográficos para proteger claves; o ASCON, construido a partir de una función esponja y especialmente eficiente en dispositivos con pocos recursos. Como vemos, opciones no faltan, y cada una tiene su pequeño superpoder criptográfico.

La criptografía simétrica es muy rápida, utiliza claves relativamente pequeñas y resulta ideal para cifrar grandes cantidades de información. Sin embargo, hay ciertos problemas que no resuelve con demasiada elegancia. El principal es la distribución de claves: antes de que dos personas puedan comunicarse de forma segura, ambas deben compartir una clave secreta. Pero ¿cómo intercambian esa clave sin que alguien la intercepte? Podrían quedar en persona, hablar en voz baja y pasarse la clave escrita en un papel, aunque no parece un sistema especialmente práctico para proteger Internet.

Además, el problema se complica a medida que aumenta el número de usuarios. Si cada pareja de participantes necesita una clave distinta, el número de claves crece rápidamente y su gestión puede convertirse en una auténtica pesadilla. La criptografía simétrica tampoco proporciona por sí sola mecanismos cómodos de firma digital o de no repudio, ya que todos los participantes que conocen una clave compartida podrían haber generado el mismo mensaje autenticado.

Debido a los problemas mencionados previamente, se inventó la criptografía asimétrica, todo comenzó con un paper publicado en 1976 por Whitfield Diffie y Martin Hellman…

10.Criptografía Asimétrica

Para resolver las limitaciones de la criptografía simétrica se inventó la criptografía asimétrica, también conocida como criptografía de clave pública. En este modelo, cada usuario dispone de dos claves relacionadas matemáticamente: una clave pública, que puede compartir con todo el mundo, y una clave privada, que debe guardar con mucho cuidado. Este sistema permite establecer secretos a través de canales inseguros, verificar firmas digitales y autenticar identidades sin necesidad de compartir previamente una clave secreta.

Eso sí, la criptografía asimétrica no vino a jubilar a la simétrica. Es más lenta, requiere claves mayores y consume más recursos. Por este motivo, los sistemas actuales combinan ambas técnicas: utilizan criptografía asimétrica para autenticar a las partes y acordar o transportar una clave de sesión, y después emplean criptografía simétrica para cifrar eficientemente toda la comunicación. En definitiva, una se encarga de las presentaciones y la otra hace el trabajo pesado. Juntas forman un equipo bastante difícil de superar.

El primer gran salto público llegó en 1976, cuando Whitfield Diffie y Martin Hellman publicaron el artículo New Directions in Cryptography. Su propuesta introducía una idea que, para la época, parecía casi magia: dos personas podían acordar una clave secreta a través de un canal completamente público sin enviar directamente esa clave. Era como ponerse de acuerdo sobre una contraseña gritándose números desde extremos opuestos de una plaza, delante de un espía, y conseguir que el espía terminara con muchos apuntes, pero ninguna respuesta útil.

Este mecanismo, conocido como intercambio de claves Diffie-Hellman, no cifra por sí solo los mensajes. Su función es permitir que dos participantes generen un secreto compartido que después puede utilizarse como clave en un algoritmo simétrico. Su seguridad se apoya en la dificultad de resolver determinados problemas matemáticos, originalmente el problema del logaritmo discreto. En lenguaje menos académico: multiplicar y elevar números es relativamente fácil, pero intentar deshacer ciertas operaciones sin conocer el secreto puede convertirse en una tarde muy larga, incluso para un ordenador con café ilimitado.

La importancia de Diffie-Hellman fue enorme porque atacaba directamente uno de los principales dolores de cabeza de la criptografía simétrica: la distribución de claves. Hasta entonces, si dos personas querían comunicarse de forma segura, primero tenían que intercambiar una clave mediante algún medio que ya fuera seguro. Es decir, para crear un canal seguro necesitaban previamente otro canal seguro. Una solución impecablemente circular, parecida a necesitar las llaves del coche para ir a buscar las llaves del coche.

Además, el trabajo de Diffie y Hellman planteó formalmente el concepto de criptografía de clave pública y la posibilidad de crear firmas digitales. Sin embargo, todavía faltaba un sistema práctico que permitiera cifrar y firmar utilizando ese nuevo modelo.

Y entonces, en 1977, llegaron Ron Rivest, Adi Shamir y Leonard Adleman, investigadores del MIT, con el algoritmo RSA, llamado así por las iniciales de sus apellidos. El sistema se difundió inicialmente en 1977 y fue publicado formalmente en 1978. Por suerte para Adleman, nadie decidió ordenar los apellidos alfabéticamente, porque ASR habría sonado bastante peor.

RSA convirtió la idea de la criptografía de clave pública en una construcción práctica. Permitía publicar una clave para que cualquiera pudiera cifrar un mensaje, mientras que únicamente el propietario de la clave privada podía descifrarlo. También permitía hacer la operación complementaria: utilizar la clave privada para producir una firma que cualquiera pudiera verificar con la clave pública.

Esto supuso tres avances fundamentales:

Cifrado sin secreto compartido previo.

Ya no era necesario reunirse en un aparcamiento oscuro para intercambiar una contraseña escrita en un papel sospechosamente doblado.

Firmas digitales.

Era posible demostrar que un mensaje procedía de una persona concreta y que no había sido modificado por el camino. En otras palabras, el equivalente digital de firmar un contrato, pero sin discutir durante veinte minutos sobre qué bolígrafo utilizar.

Autenticación de identidades.

Las claves públicas podían vincularse a personas, servidores u organizaciones mediante certificados digitales. Así, un usuario podía tener cierta confianza en que estaba hablando con su banco y no con un señor llamado Paco que había registrado banco-muy-seguro-definitivo.com.

Existe, además, un giro histórico interesante. Años después se supo que investigadores del servicio de inteligencia británico GCHQ habían desarrollado ideas equivalentes antes de las publicaciones académicas. James Ellis había planteado el concepto de cifrado no secreto en 1969, Clifford Cocks desarrolló en 1973 un sistema equivalente a RSA y Malcolm Williamson obtuvo posteriormente una construcción equivalente a Diffie-Hellman. Sin embargo, aquellos trabajos permanecieron clasificados durante décadas (Por qué el servicio de inteligencia británico decidió clasificar estos trabajos que mejoraban increíblemente la seguridad de las comunicaciones lo dejamos a interpretación de cada uno).

Con el tiempo aparecieron otros sistemas asimétricos, como la criptografía de curva elíptica, que permite alcanzar niveles de seguridad elevados utilizando claves más pequeñas que las de RSA. Esto reduce el almacenamiento, el ancho de banda y la cantidad de cálculos necesarios. En resumen, consigue una seguridad considerable sin obligar al procesador a solicitar una baja laboral.

Pero la criptografía asimétrica seguía siendo bastante más lenta que la simétrica. La solución fue construir sistemas híbridos:

El cliente contacta con el servidor.

El servidor demuestra su identidad mediante un certificado digital.

Ambos acuerdan una clave de sesión utilizando criptografía asimétrica.

A partir de ahí, emplean cifrado simétrico para proteger los datos.

Finalmente, todo el mundo finge que este proceso no acaba de ocurrir en una fracción de segundo cada vez que aparece un candado en el navegador.

Este modelo híbrido es una de las bases de protocolos como TLS, utilizado para proteger las comunicaciones mediante HTTPS. La criptografía asimétrica resuelve el problema de la confianza y el establecimiento inicial de claves, mientras que la simétrica proporciona la velocidad necesaria para transmitir grandes cantidades de información.

Por tanto, Diffie-Hellman y RSA no hicieron obsoleta la criptografía simétrica. Lo que hicieron fue permitir que pudiera utilizarse a gran escala entre personas y sistemas que nunca se habían comunicado antes. Sin ellos, comprar por Internet, utilizar banca electrónica, instalar actualizaciones firmadas o conectarse de forma segura a un servidor sería bastante más complicado (por no decir imposible de hacerse de forma eficiente y segura).

Trapdoor functions

Una función trampa, o trapdoor function (TDP) , es una función  que puede calcularse eficientemente en un sentido, pero que resulta computacionalmente difícil de invertir sin conocer cierta información secreta denominada trampa. Cuando se dispone de dicha trampa, la inversión puede realizarse de manera eficiente.

Sean  e  dos sets finitos, una trapdoor function  se define sobre  como tres algoritmos eficientes  dónde:

es un algoritmo probabilístico de generación de clave que se invoca como  dónde  es la clave pública, y  la clave secreta o privada.

es un algoritmo determinista  dónde  es la clave pública generada por , y . La salida

es un algoritmo determinista  dónde  es la clave secreta generada por , y . La salida

Adicionalmente siempre se cumple que para todo par  generado por , y para todo :

En el caso especial dónde , entonces  no es solo uno a uno, sino que además es sobre sobre el mismo espacio, por lo que  será una permutación sobre el set , en este caso especial llamaremos a  una trapdoor permutation sobre .

A diferencia de las PRPs dónde la propiedad de seguridad que nos interesaba es la indistinguibilidad de una salida verdaderamente aleatoria, en el caso de las trapdoor Permutations, nos interesa la one wayness (OW) la cual nos dice que dados  y , para un  desconocido, es difícil calcular  sin el conocimiento de .

es una trapdoor function segura si para “eff” ppt  :

es “insignificante”

EJERCICIO:

Juan y Pedro, acaban de aprender el funcionamiento de una trapdoor function, y han decidido crear su intercambio de claves asimétrico dada una trapdoor permutation segura , el protocolo funciona de la siguiente manera:

Analiza las propiedades de seguridad de este esquema.

SOLUCION:

Aunque al ser  segura, nos garantiza que un atacante pasivo no va a poder recuperar  a partir de , esto no significa por siso lo que este intercambio de claves sea seguro. Entre los problemas más importantes que tiene el protocolo:

No tiene indistinguibilidad, cualquiera puede ver si Pedro está cifrando dos veces el mismo valor, y por lo cuál se está repitiendo la misma clave.

Ni Juan Autentica a Pedro ni Pedro autentica a Juan, por lo que ninguno tiene ninguna garantía de que el mensaje que reciben es legítimo.

Es totalmente vulnerable a un ataque man in the middle.

No hay confirmación de que los dos estén usando la misma clave al final del protocolo

no está elegido de forma uniformemente aleatoria.

Un atacante activo puede hacer un replay attack muy fácilmente

No hay forward secrecy ni backward secrecy.

Esto significa que una trapdoor function segura no es suficiente para construir un intercambio de clave seguro, como iremos viendo necesitamos más propiedades.

RSA trapdoor permutation

Todos los mecanismos basados en RSA, como el cifrado RSA, las firmas RSA, o determinados mecanismos de encapsulación de claves (KEM) parten de una misma operación matemática: la trapdoor permutation de RSA. Esta permutación se basa en aritmética modular, y se construye de la siguiente forma.

Primero se seleccionan dos números primos grandes (del orden de miles de bits) y distintos,  y , y se calcula

El valor  lo denominaremos módulo RSA. También se elige un exponente público  normalmente , el cual debe cumplir unas propiedades aritméticas que facilitarán las operaciones en RSA. La trapdoor permutation de RSA transforma un elemento

en otro elemento del mismo grupo multiplicativo mediante la operación

Aquí  representa el conjunto de números enteros entre  y  que son coprimos con . Dicho de una forma más intuitiva, la operación consiste en elevar  a , y quedarse con el resto de la división entre . La clave pública  está formada por:

Cualquier persona que conozca  puede calcular para cualquier :

Para invertir la operación se utiliza un exponente privado  calculado tal que sea el inverso de  módulo  (también llamada función phi de Euler)

Dónde  es el número de elementos de , es decir, el número de números menor que  y coprimos con . En el caso especial usado en RSA dónde , siempre se cumple que:

se calcula a partir de  ,  y  con el algoritmo extendido de Euclides, el cual nos permite calcular el inverso de un número módulo  , por ello conocer  o  , también nos permite conocer la clave privada . Para recuperar el valor original calculamos:

Por tanto, según el modelo de trapdoor permutation, podemos definir la función pública y su inversa como:

Interpretación desde la criptografía aplicada:

Dado que este es un curso de criptografía aplicada, no nos vamos a meter en la demostración matemática de porque se considera difícil de calcular  dados . Lo importante es comprender las siguientes propiedades prácticas:

en RSA es un algoritmo que primero genera dos primos  y  de forma uniformemente aleatoria, y luego calcula N a partir de ellos. Después establece  y  como  , calcula  con el algoritmo extendido de Euclides, y establece  como clave privada.

Todo el mundo puede calcular  para cualquier , pero solo si tienes  , puede evaluar  para un valor

La transformación es una permutación sobre su dominio, por lo que:

RSA opera sobre número enteros, no sobre textos archivos o mensajes, por lo que para procesar cualquier dato con RSA, primero hay que convertirlo en un entero  .

Como curiosidad, RSA tienes los siguientes tamaños de clave, los cuales son equivalentes en seguridad a AES tal que:

Tamaño Clave

RSA-2048

RSA-3072

RSA-4096

Módulo N

2048 bits

3072 bits

4096 bits

Primo p

1024 bits

1536 bits

2048 bits

Primo q

1024 bits

1536 bits

2048 bits

Clave secreta d

hasta 2048 bits

Hasta 3072 bits

Hast 4096 bits

Seguridad clásica según NIST

112 bits

128 bits

140 bits(aprox)

(nota, el valor del exponente público  es siempre el mismo = 65537)

Como podemos observar, tamaños de clave mucho más grandes proporcionan muchos menos bits de seguridad clásica, si quisiéramos los 256 bits de seguridad clásica de AES necesitaríamos un módulo de RSA de 15360 bits, algo rara vez usado en el mundo real. Esto es algo común en la criptografía simétrica, dónde el tamaño de clave no representa el nivel de seguridad clásica en bits a diferencia de la mayoría de los algoritmos simétricos modernos.

EJERCICIO:

¿Si simplemente convertimos un mensaje  en un número , y aplicamos , ¿el cifrado resultante será considerado “un cifrado seguro”?

Si usamos un esquema de intercambio de clave seguro basado en RSA-4096, y luego con la clave intercambiada usamos AES256-EAX para cifrar los mensajes, ¿Qué nivel de seguridad clásica en bits tendrá el protocolo?

SOLUCION:

Tal y como hemos visto previamente, para que un cifrado sea seguro, debe de por lo menos tener la noción de seguridad IND-CPA, pero ya se ha demostrado que ningún cifrado determinista puede ser IND-CPA, por lo que utilizar la trapdoor function de RSA como cifrado no nos resultará en un cifrado seguro.

Adicionalmente RSA es totalmente maleable, ni siquiera es NM-CO ya que dados dos textos cifrados  y  ,al multiplicarlos , nos dará un ciphertext completamente válido, que al descifrarse dará como resultado , lo cual nos permite hacer cambios controlados en el texto plano modificando el texto cifrado.

Por lo que RSA trapdoor permutation por sí solo NO es un cifrado seguro.

El nivel de seguridad clásica total de un criptosistema siempre es el equivalente al de su primitiva menos segura, que en este caso será RSA-4096, por lo que el nivel de seguridad clásica del esquema será de alrededor de 140 bits

Diffie-Hellman key Exchange

El algoritmo Diffie-Hellman es un mecanismo que permite a dos participantes establecer un secreto compartido a través de un canal público. A diferencia de RSA, no es una trapdoor permutation. Utiliza la exponenciación modular en un grupo multiplicativo finito y su seguridad se basa en el problema del logaritmo discreto.

Funciona de la siguiente manera:

Se escogen dos parámetros públicos:

, un primo grande

, un generador del subgrupo multiplicativo (nota: un generador es un número  cuyas potencias módulo  producen todos los elementos del grupo , por ejemplo 2 es generador en módulo 11)

Estos dos valores son públicos y los puede conocer Alice, Bob, o cualquier adversario sin problema.

Alice elige de forma uniformemente aleatoria una clave privada , y calcula su clave pública tal que:

Bob elige de forma uniformemente aleatoria una clave privada , y calcula su clave pública tal que:

Después, Alice envía  a Bob, y Bob envía  a Alice. Los dos calculan:

Alice calcula:

Bob calcula:

Ambos obtienen exactamente el mismo valor:

Interpretación desde la criptografía aplicada:

La clave privada serían los valores  y , los cuales se tienen que escoger de forma uniformemente aleatoria.

La clave pública son los valores  y  . Los valores  y  son públicos, y se deben de acordar antes de iniciar el protocolo. Normalmente vienen definidos en el estándar según los tamaños de clave que escojamos.

Diffie-Hellman sobre campos finitos tiene los siguientes tamaños de clave estandarizados:

Tamaño del grupo

Clave pública

Clave privada mínima

Seguridad clásica

FN-DH-2048

2048 bits

225 bits

103 bits

FN-DH-3072

3072 bits

275 bits

128 bits

FN-DH-4096

4096 bits

325 bits

150 bits

(La base generadora  es 2 en todos los tamaños estandarizados ya que facilita mucho los cálculos)

EJERCICIO:

Juan y Pedro acaban de descubrir el intercambio de claves Diffie-Hellman, y han decidido establecer el siguiente protocolo para intercambiar claves utilizando uno de los tamaños de clave estandarizados:

Analiza las propiedades de seguridad de este esquema.

SOLUCION:

Claramente este protocolo para establecer un secreto compartido es totalmente inseguro, debido a que:

Es totalmente vulnerable a man in the middle (explicar ataque)

no tiene porque seguir una distribución uniformemente aleatoria, esto significa que no se debe de utilizar directamente como clave para un cifrado simétrico, si no que se debe de usar como secreto inicial junto a una función de derivación de claves (KDF) para derivar una clave simétrica.

OAEP

Para hacer un cifrado seguro (IND-CCA) a partir de una permutación trampa, vamos a utilizar el Optimal Asymmetric Encryption Padding (OAEP), OAEP es comúnmente usado junto a RSA trapdoor permutation, y llamado RSA-OAEP. Este esquema de cifrado crea un string de bits de el mismo tamaño que el módulo al rellenando el mensaje que vamos a cifrar con datos extra y bits generados de forma uniformemente aleatoria, y después lo procesa con la trapdoor permutation de RSA.

OAEP utiliza un DRBG con una semilla de bits uniformemente aleatoria para asegurar la no maleabilidad y la indistinguibilidad del texto cifrado al aleatorizarlo. Está probado que mientras la TPD que se use cumpla la propiedad de One-Wayness, los bits generados por el DRBG sean impredecibles para un adversario, y la función de hash utilizada sea resistente a colisiones, la construcción criptográfica tendrá la noción de seguridad IND-CCA.

Nota: Se debe utilizar OAEP siempre que se quiera cifrar con RSA, hacer c = RSA (pk, p) es totalmente inseguro.

Para cifrar un mensaje con OAEP:

Como podemos observar, se genera un string de bits aleatorios con un DRBG, y se calcula , dónde  es una constante que viene definida en el estándar de longitud  , y el string de ceros con un uno al final, es el padding necesario, la función  da un output de la misma longitud que . Después calculamos  dónde  da un output de la misma longitud que . Por último, formamos el string  el cual debe de tener el tamaño de entrada de la permutación trampa utilizada, y utilizamos la clave pública para computar  ).

EJERCICIO:

¿Cómo descifraríamos un ciphertext en la construcción criptográfica OAEP?

SOLUCION:

P vs NP

El problema P frente a NP es una de las grandes preguntas abiertas de la informática teórica. De forma simplificada, P es la clase de problemas que un ordenador puede resolver en tiempo polinómico, mientras que NP es la clase de problemas cuyas soluciones afirmativas pueden verificarse en tiempo polinómico cuando se proporciona un certificado adecuado. Es importante señalar que NP no significa “tiempo no polinómico”, sino nondeterministic polynomial time. Tampoco se ha demostrado que los problemas de NP no puedan resolverse en tiempo polinómico, pues esa es precisamente la cuestión que plantea P frente a NP. Por ejemplo, encontrar la combinación correcta de un candado puede ser difícil, pero comprobar que una combinación concreta funciona es inmediato. La pregunta es si todos los problemas cuyas soluciones pueden verificarse eficientemente también pueden resolverse eficientemente. Si fuera así, tendríamos P = NP, de lo contrario, existirían problemas cuyas soluciones serían fáciles de comprobar, pero difíciles de encontrar.

Esta distinción es fundamental para la criptografía, ya que muchos sistemas criptográficos dependen de una asimetría computacional: realizar una operación debe ser sencillo, pero invertirla sin conocer determinada información secreta debe resultar extremadamente difícil. Si se demostrara que P = NP y, además, se descubrieran algoritmos suficientemente prácticos, buena parte de la criptografía basada en problemas computacionalmente difíciles quedaría amenazada. Sin embargo, demostrar que P ≠ NP tampoco probaría automáticamente que un algoritmo criptográfico concreto fuera seguro. La seguridad de cada sistema depende de hipótesis matemáticas específicas, de los parámetros empleados, de su implementación y de que no existan ataques especializados más eficientes.

La seguridad de la permutación con trampa de RSA está relacionada con la dificultad de factorizar números compuestos grandes. Dados dos números primos y, es sencillo calcular su producto. Sin embargo, dado únicamente , se considera difícil recuperar los factores  y . En la actualidad no se conoce ningún algoritmo clásico que permita factorizar enteros generales en tiempo polinómico, aunque tampoco se ha demostrado que tal algoritmo no pueda existir. Diffie-Hellman, por su parte, se basa en el problema del logaritmo discreto y en otros problemas relacionados. Dados un generador , un exponente secreto  y un módulo primo , es sencillo calcular:         . En cambio, dados ,  y , se considera computacionalmente difícil recuperar .

Dentro de NP existen problemas denominados NP-completos, considerados los más difíciles de esta clase en un sentido matemático preciso: todos los problemas de NP pueden transformarse, mediante una reducción ejecutable en tiempo polinómico, en cualquiera de ellos. Por tanto, si se encontrara un algoritmo polinómico para resolver un solo problema NP-completo, se podría utilizar para resolver todos los problemas de NP en tiempo polinómico y quedaría demostrado que P = NP. Esto tendría consecuencias muy importantes para la criptografía, pero no significa necesariamente que toda la criptografía moderna se volviera insegura de manera inmediata. El efecto práctico dependería de la eficiencia real de los algoritmos descubiertos y del tipo de criptografía utilizado. Además, los problemas de factorización y logaritmo discreto no se conocen como NP-completos, por lo que demostrar que P ≠ NP no demostraría directamente que RSA o Diffie-Hellman fueran seguros.

Un ejemplo clásico es el problema del viajante, conocido como Travelling Salesman Problem o TSP. En su versión de optimización, un viajante debe visitar varias ciudades, pasar por cada una exactamente una vez, regresar al punto de partida y minimizar la distancia total recorrida. Esta versión es NP-hard. Su versión de decisión pregunta si existe una ruta que visite todas las ciudades y cuya longitud total sea menor o igual que un límite determinado , esta versión sí es NP-completa. No se conoce ningún algoritmo polinómico que resuelva todos los casos del problema, pero, si se proporciona una ruta candidata, es posible comprobar eficientemente que visita todas las ciudades, que regresa al punto de partida y que su longitud no supera el límite establecido.

Curvas elípticas

La criptografía sobre curvas elípticas conocida como ECC (Elliptic Curve Cryptography) es una familia de técnicas de criptografía asimétrica basada en la aritmética de los puntos de una curva elíptica definida sobre un cuerpo finito. A partir de ella se construyen:

Algoritmos de Intercambio de claves

Algoritmos de firma digital

Protocolos criptográficos más complejos

La principal ventaja de la ECC sobre la criptografía asimétrica clásica (RSA, DH, etc)es que proporciona un nivel de seguridad elevado utilizando claves considerablemente más pequeñas que sistemas clásicos basados en factorización o exponenciación modular. Esa diferencia puede reducir el espacio de almacenamiento, el ancho de banda y el coste de determinadas operaciones.

¿Qué es una curva elíptica?

Una curva elíptica es una curva en un plano. Un set de puntos con coordenadas  e  , la ecuación de una curva define todos los puntos que pertenecen a una curva en concreto. En criptografía se trabaja típicamente con un tipo específico de curvas elípticas llamadas curvas de Weierstrass cuya ecuación que las define tiene la forma de:  (forma de Weierstrass) dónde  y  son dos constantes que definen la forma de la curva. Por ejemplo, la curva definida por la ecuación                    tiene la forma:

En la figura podemos ver todos los puntos que pertenecen a la curva al satisfacer la ecuación que la define, en este curso nos centraremos únicamente en las curvas elípticas que tienen la forma de Weierstrass, pero cabe recalcar que hay muchos otros tipos de curvas elípticas que también se pueden usar para operaciones criptográficas.

Cabe recalcar que no todos los valores de  producen puntos pertenecientes a la curva, en la curva , para  se obtiene  , ecuación la cual no tiene solución dentro de los números reales. En cambio, para  , tendremos  , que tiene dos soluciones:  e  , lo que significa que la curva es simétrica respecto del eje .

La curva anterior era un ejemplo para que quedara claro la estructura de una curva elíptica, pero en el mundo real las curvas que nos interesan en la criptografía son curvas sobre números enteros solo (los cuales excluyen a los decimales). Por ejemplo, la curva definida previamente  sobre  (el set de enteros módulo 191), da como resultado la siguiente curva elíptica:

En las curvas expresadas en forma de Weierstrass se pueden realizar de manera sencilla las siguientes operaciones:

Sumar dos puntos.

Duplicar un punto.

Multiplicar un punto por un escalar.

Estas operaciones se definen mediante fórmulas algebraicas que representan determinadas construcciones y transformaciones geométricas sobre la curva.

En la práctica toda la criptografía ECC trabaja con coordenadas  e  que son números enteros módulo un primo enorme  (En otras palabras, números en el campo finito ). Al igual que la seguridad en RSA y DH depende del tamaño de los números elegidos, en la criptografía ECC la seguridad depende del número de puntos que tenga una curva elíptica (por regla general, el número de puntos en una curva )

El problema del logaritmo discreto sobre curvas elípticas

Al igual que en Diffie Hellman, dónde es difícil encontrar un exponente  dado una base  , dónde  (problema del logaritmo discreto), en la criptografía ECC hay un problema similar dónde dado un punto base  y un punto  dónde  , se considera un problema difícil encontrar el número , a este problema se le llama el problema del logaritmo discreto sobre curvas elípticas (ECDLP), y a diferencia del problema del logaritmo discreto convencional, te permite trabajar con números mucho más pequeños mientras mantiene un nivel de seguridad similar.

Toda la seguridad de la ECC se basa en el ECDLP el cual se cree que es difícil. Por regla general, la seguridad computacional en bits de un esquema criptográfico de curva elíptica viene determinada por el primo  que define el módulo, y tiene un nivel de seguridad aproximado de  bits.

Diffie-Hellman sobre curvas elípticas (ECDH)

La versión sobre curvas elípticas del protocolo Diffie-Hellman, denominada ECDH, es análoga a la versión clásica de DH, pero opera en un grupo de puntos de una curva elíptica:

En primer lugar, se establecen unos parámetros públicos comunes. Estos incluyen un campo finito de la forma  , una curva elíptica definida sobre dicho campo y un punto base  de orden . El punto  desempeña un papel similar al del generador utilizado en DH clásico.

Alice elegiría de forma uniformemente aleatoria un número  y calcularía  (el punto  multiplicado por el entero  , y mandaría  a Bob.

Bob elegiría de forma uniformemente aleatoria un número  y calcularía  (el punto  multiplicado por el entero  , después calcularía el secreto compartido           , y mandaría  a Alice.

Alice calcularía el secreto compartido como:

Ambos derivarían una clave simétrica  a partir de , y después usarían un cifrado autenticado para comunicarse.

Actualmente ECDH es el algoritmo de intercambio de claves más utilizado, y es el algoritmo precuántico que debes de utilizar cuándo quieras hacer un intercambio de claves a través de un canal inseguro.

La seguridad computacional de ECDH viene definido por la curva elegida. Tal que:

Curva elíptica

Tamaño de la clave privada

Tamaño de la clave pública comprimida

Seguridad clásica

Secp224r1

224 bits

232 bits

112 bits

Secp256r1

256 bits

264 bits

128 bits

secp256k1

256 bits

264 bits

128 bits

Curve25519

256 bits

256 bits

128 bits

secp384r1

384 bits

392 bits

192 bits

Curve448

448 bits

448 bits

224 bits

secp521r1

521 bits

536 bits

256 bits

Las curvas secp tiene la forma de Weierstrass, mientras que Curve25519 y Curve448 tiene la forma de Montgomery.

Por último, las curvas brainpool son una familia de curvas europeas sobre campos finitos con la forma de Weierstrass que se generaron de manera pseudoaleatoria y fiable .

11.Firmas digitales

Hasta ahora, nos hemos centrado en resolver el problema del intercambio de una clave simétrica a través de un canal inseguro. Sin embargo, los protocolos estudiados presentan una limitación fundamental: aunque permiten establecer un secreto compartido, no garantizan necesariamente la identidad de las partes que intervienen en la comunicación.

Como consecuencia, estos protocolos pueden ser vulnerables frente a un atacante activo capaz de interceptar, modificar, eliminar o inyectar mensajes. En particular, si el receptor no puede autenticar al emisor y el emisor tampoco puede autenticar al receptor, un adversario podría hacerse pasar por cualquiera de ellos y situarse en medio de la comunicación.

Una primera solución podría consistir en utilizar un MAC. Pero lo malo es que un solo MAC permite comprobar tanto la integridad de un mensaje como su procedencia si el emisor y receptor compartan previamente una clave secreta (Volvemos a tener el problema del establecimiento de claves simétricas). Incluso si dispusiéramos de un mecanismo seguro para distribuir las claves, cada nodo de una red necesitaría mantener una clave secreta diferente con cada uno de los demás nodos con los que quisiera comunicarse de manera independiente. En una red formada por  participantes, esto puede requerir hasta  claves compartidas distintas.

Estas limitaciones ponen de manifiesto la necesidad de un mecanismo de autenticación que no dependa de que cada pareja de participantes comparta previamente un secreto diferente. La criptografía asimétrica proporciona ese mecanismo mediante las firmas digitales.

Un esquema de firma  se define como tres algoritmos eficientes  dónde  es el algoritmo de generación de claves,  es el algoritmo de firma, y  es el algoritmo de verificación de firmas, tal que:

es un algoritmo probabilístico que no recibe input, y genera como output un par de claves , dónde  sería la clave secreta de firma, y  la clave pública de verificación de firma.

es un algoritmo probabilístico usado como  ,  es la clave secreta de firma,  es el mensaje que estamos firmando, y  es la firma.

es un algoritmo determinístico usado como , devuelve o 1 (firma aceptada) o 0 (firma rechazada)

Todo esquema de firma  debe de cumplir que:

Al igual que los algoritmos MAC, la seguridad de un esquema de firma  viene definida por la noción de seguridad EUF-CMA, la cual recordamos que exige que, aun siendo un adversario capaz de firmar mensajes a su disposición con un oráculo: , el adversario  no puede generar un par  el cual . Formalizando esta definición:

El retador  usa  para generar un par de claves , después envía  al adversario .

pide al retador las firmas que quiera sobre mensajes elegidos: los cuales decimos que pertenecen al conjunto  (queried messages).

El retador devuelve a  las firmas de los mensajes pedidos: .

El adversario genera un par  y se lo manda al retador.

El adversario gana si la probabilidad de que el retador acepte no es despreciable, tal que: .

La ventaja del adversario contra el esquema de firma vendría definida por:

Si la ventaja es despreciable ( ), podemos afirmar que el esquema de firma  es seguro.

EJERCICIO:

Sea  un esquema de firma seguro, se generan dos pares de claves , , ¿cuáles de los siguientes esquemas de firma son seguros?

dónde  es el mensaje dividido en dos partes.

SOLUCION:

Un adversario  puede construir una falsificación con una ventaja de 1 tal que:

pide  y  y obtiene  y

El adversario envía como falsificación: (, ) (

siempre devolverá  como resultado, permitiendo hacer falsificaciones en el esquema de forma trivial, por lo que el esquema es totalmente inseguro.

Para falsificar una firma de un mensaje no consultado al oráculo previamente ,  un adversario  debe proporcionar tal que al menos una de las dos firmas sea válida, es decir, una de las siguientes dos opciones:

Como  no ha podido ser consultado al oráculo de firma, el adversario no puede obtener de ninguna manera la firma de  ni bajo  ni . Y como sabemos que el esquema de firma  es seguro. El adversario no podrá crear una falsificación de  con ventaja no despreciable, por lo que el esquema es seguro.

Un adversario  puede construir una falsificación con un ataque de combinación de la siguiente manera:

Un adversario pide una firma para dos mensajes distintos  y  , y obtiene:  dónde  y  (decimos que  y que

El adversario combina un mensaje nuevo:  , como consecuencia:  , ahora combina la firma:

, y presenta como falsificación

El retador comprueba:  y comprueba . Por lo que la falsificación quedaría validada.

El adversario por lo tanto gana con probabilidad 1, y el esquema es totalmente inseguro.

EJERCICIO:

Al igual que los cifrados asimétricos dónde el input space  suele ser pequeño, en muchos esquemas de firma, el input space de firma  es muy pequeño (digamos ). ¿Cómo modificarías el esquema de firma para poder firmar mensajes de longitud arbitraria?

SOLUCION:

La modificación estándar consiste en aplicar el paradigma hash-then-sign: primero se comprime el mensaje arbitrariamente largo mediante una función criptográfica y después se firma el resumen, cuyo tamaño sí pertenece al espacio de entrada del esquema original.

Pregunta dentro de la solución: ¿Bastaría con que la función de hash fuera resistente a segundas preimágenes?, ¿O necesitaría ser resistente a colisiones?

Respuesta: Es necesaria la resistencia a colisiones.

EJERCICIO:

¿Es seguro firmar con RSA tal que:  dónde  puede ser cualquier número entre  y ?

¿Cómo utilizaríamos la TDP de RSA para crear un esquema de firma EUF-CMA?

Firmas digitales: Propiedad del no repudio

Previamente hemos estudiado las propiedades criptográficas de la confidencialidad, integridad y autenticidad. Ahora vamos a introducir una nueva propiedad criptográfica asociada a las firmas digitales: la no repudio.

La no repudio en las firmas digitales es la propiedad criptográfica que garantiza que el emisor de un mensaje o documento no puede negar legítimamente haberlo firmado, y que el receptor puede demostrar esa autoría ante un tercero (como un juez o un sistema de arbitraje). Funciona de la siguiente manera:

Alice pone su clave pública de verificación de un esquema de firma elegido dónde previamente se ha ejecutado  de un esquema de firma  en un repositorio público de manera que quede constancia de que  es una clave pública asociada a Alice.

Alice puede firmar un mensaje   con su  y el algoritmo de firma  , para generar una firma  asociada a ese documento.

Cualquiera puede validar con la  pública que  es una firma hecha por Alice de  legítima.

El argumento criptográfico y legal que impide que Alice pueda negar la autoría de la firma  se basa en:

Como solo Alice posee  , y el esquema de firma usado se considera EUF-CMA, solo ella ha podido emitir esa firma válida.

Si alguien intentara argumentar que  ha sido modificado, la validación de la firma  sobre el mensaje  con  fallaría instantáneamente, por lo que el mensaje firmado es exactamente el mismo que fue firmado por Alice.

Es computacionalmente imposible adivinar la clave privada a partir de la pública.

ECDSA

El Elliptic Curve Digital Signature Algorithm (ECDSA) es actualmente uno de los algoritmos de firma digital más utilizados a nivel mundial. Este esquema ha reemplazado en gran medida al estándar DSA definido por el NIST y, en muchos casos, a las firmas basadas en RSA. Su principal ventaja radica en que proporciona un nivel de seguridad equivalente utilizando claves y firmas significativamente más pequeñas, lo que reduce los requisitos de almacenamiento y procesamiento. En la actualidad, ECDSA se emplea ampliamente en protocolos de seguridad como TLS y SSH, y constituye el algoritmo de firma predominante en las blockchains, incluida Bitcoin.

La generación de claves es bastante más sencilla que en otros algoritmos asimétricos, al igual que en ECDH, la clave pública consiste en un punto generador  de la curva el cual es público y fijo, y un punto  , la clave privada es el número  que multiplica .

Para generar una firma de un mensaje con su algoritmo de firma , primero hay que hashear el mensaje con una función de hash resistente a colisiones tal que:

El valor  se interpretará a partir de ahora como un número entero entre  y  (siendo  el número de puntos que pertenecen a la curva, también llamado orden).

Después se elige un valor de forma uniformemente aleatoria un valor secreto  que está entre  y , y se calcula:

un punto en la curva con dos coordenadas  e  , con la coordenada  calculamos los valores:

La firma de  con la clave privada  entonces consistirá en los valores , cada uno de los valores tendrá el mismo tamaño que el tamaño de las coordenadas de la curva en bits, si la curva tiene coordenadas de 256 bits, la firma tendrá 256 bits de  y 256 bits de  con un tamaño total de 512 bits.

Para verificar la firma, primero se calcula otra vez  , después se calcula el valor  como:

El valor  es el inverso del valor  de la firma, después se calculan los valores :

Por último, se calcula un punto  en la curva de acuerdo con la siguiente fórmula:

La firma se da por buena si la coordenada  de P es la misma que el valor  de la firma.

Explicación de porque esto funciona para despistados:

El proceso funciona porque al substituir  en la fórmula, tenemos:

Y si desarrollamos :

Esto nos dice que  es igual a el valor  escogido de forma uniformemente aleatoria en el proceso de firma  , y que , es decir, tanto en el algoritmo de verificación como en el algoritmo de firma se calcula el mismo punto , y en el algoritmo de verificación se comprueba que la coordenada  del punto en la curva  es igual que la coordenada  en la firma.

EJERCICIO:

¿Qué ventajas y desventajas tiene ECDSA sobre RSA como esquema de firma?

SOLUCION:

Como ventaja, el tamaño de las firmas es mucho menor en ECDSA, la velocidad de firma también es menor, y la longitud de las claves también es mucho menor.

Como desventaja, es un sistema claramente más complejo, y la velocidad de verificación de firma suele ser más pequeña, ya que en RSA con un módulo no muy grande, calcular  es una operación muy barata. Por lo que en esquemas dónde se firme una sola vez, y se verifique muchas veces la firma, usar RSA por encima de ECDSA puede ser rentable.

EJERCICIO:

ECDSA es un esquema de firma aleatorizado dónde firmar dos veces el mismo mensaje, siempre dará dos firmas diferentes, esto requiere el uso de un generador de números seguro para poder firmar mensajes. Explica que pasaría si simplemente el nonce secreto  fuera parte de la clave privada, lo generara , y lo reutilizáramos para firmar varios mensajes junto a .

SOLUCION:

Si se reutiliza el valor , un atacante podría fácilmente combinar dos firmas de dos mensajes  para obtener el valor secreto .Para ello, como  , podría calcular  , que al despejar:  (esto es posible ya que al reutilizar , sucede que .

Con el valor , puedes despejar la clave secreta  de la ecuación

Ya que conocerías el valor de todos los parámetros menos , tal que:

Por lo que provocar una colisión en el nonce  es sinónimo de romper cualquier garantía de seguridad del esquema de firma ECDSA. Como curiosidad, esta vulnerabilidad fue explotada en el esquema de firma de juego de la Play Station 3 para poder recuperar la clave de firma , y con ello poder firmar copias pirata de videojuegos como oficiales.

Winternitz One-Time Signature (WOTS)

WOTS es un esquema de firma digital de un solo uso basado exclusivamente en funciones hash. Su seguridad se basa en las propiedades de las funciones de hash criptográficas. WOTS está parametrizado con:

: una función hash criptográfica

: longitud de salida en bytes de

: número de cadenas hash utilizadas

: parámetro de Winternitz, suele ser una potencia de 2

Primero se elige una función de hash segura , y el parámetro  que permite un trade-off entre la longitud de las cadenas de hash utilizadas, y el tamaño de la firma y las claves.

Se calcula el parámetro  de acuerdo con las fórmulas:

Ahora se calcula primero la clave privada , dónde cada  tiene  bytes de longitud, y después la clave pública  a partir de la clave privada, para ello evaluamos  sobre cada subclave privada  un número total de  veces, por ejemplo, si  :

Para firmar un mensaje  , calculamos , y ponemos  en base  tal que:

Después calculamos un checksum (Un pseudohash):

La longitud de  es  ,  también se escribe en base  , y se concatena con  en base  también. Para generar la firma aplicamos  sobre cada  un número total de  veces, calculando de esta manera eslabones intermedios en la cadena de hashes. El conjunto de estos valores intermedios es la firma:

La firma al igual que la clave pública y la secreta, tendrá una longitud de:  bytes.

Para verificar el mensaje, un verificador simplemente:

Calcula , y lo escribe en base  tal que:

Calcula sobre cada eslabón de la firma  la función hash  un total de  veces.

Comprueba si el final de cadena resultante tiene el mismo valor que la clave pública , si todas las cadenas acaban en un valor similar a su  correspondiente, se acepta la firma, si no, se rechaza.

El nivel de seguridad computacional del esquema es de  bits, y viene definido por la función de hash  utilizada.

EJERCICIO:

¿Por qué el esquema WOTS se vuelve inseguro completamente si se reutiliza la misma clave privada para firmar varios mensajes?

SOLUCION:

WOTS se vuelve inseguro al reutilizar una clave porque cada firma revela posiciones intermedias de las mismas cadenas hash. Desde una posición revelada, cualquiera puede avanzar aplicando la función hash, aunque no pueda retroceder. Al firmar mensajes distintos se exponen posiciones diferentes, y un atacante puede combinar la información de todas las firmas para calcular más valores válidos de cada cadena.

La suma de comprobación evita esa manipulación cuando solo existe una firma, pero pierde su garantía al disponer de revelaciones procedentes de varias. Por ello, aumenta considerablemente la posibilidad de construir una firma para un mensaje nuevo sin conocer la clave privada original.

12.Protocolos de comunicación criptográficos

Hasta ahora hemos estudiado las principales primitivas y construcciones criptográficas empleadas en la seguridad de la información. Entre ellas se encuentran los sistemas de cifrado simétrico y asimétrico, las funciones resumen, los códigos de autenticación de mensajes, las firmas digitales y los protocolos de acuerdo de claves. También hemos analizado algunas de sus instanciaciones más conocidas y estandarizadas, así como las propiedades de seguridad que proporcionan de manera individual.

Estas primitivas permiten proteger la información mediante propiedades fundamentales como la confidencialidad, que evita que los datos puedan ser conocidos por entidades no autorizadas; la integridad, que permite detectar modificaciones de la información; la autenticidad, que proporciona garantías sobre la identidad de una entidad o el origen de un mensaje; y el no repudio, que permite atribuir determinadas operaciones a una entidad mediante mecanismos como las firmas digitales. Sin embargo, una primitiva criptográfica aislada no suele ser suficiente para proteger un sistema o una comunicación completa.

En una aplicación real, las primitivas deben combinarse siguiendo una secuencia de operaciones y un conjunto de reglas bien definido. Por ejemplo, para establecer una comunicación segura, dos participantes pueden necesitar autenticarse, negociar algoritmos, acordar una clave de sesión, confirmar que ambos han obtenido la misma clave y emplearla posteriormente para proteger los mensajes intercambiados. El conjunto ordenado de estos mensajes, cálculos y comprobaciones constituye un protocolo criptográfico.

Un protocolo criptográfico puede definirse como un conjunto de reglas que especifica cómo deben interactuar dos o más participantes mediante el intercambio de mensajes y el uso de operaciones criptográficas. La especificación del protocolo determina qué información genera cada participante, qué claves utiliza, qué mensajes transmite, qué comprobaciones realiza y cómo debe reaccionar ante errores o mensajes inesperados. Su objetivo es alcanzar determinadas propiedades de seguridad incluso cuando la comunicación tiene lugar a través de un canal controlado por un adversario.

Por tanto, la seguridad de un protocolo no depende únicamente de que sus primitivas criptográficas sean seguras. También depende de la manera en que estas se combinan, del orden de los mensajes, de la vinculación entre identidades, claves y sesiones, de la generación de valores aleatorios y de la gestión del ciclo de vida de las claves. Un protocolo puede utilizar algoritmos individualmente seguros y, aun así, presentar vulnerabilidades si permite reutilizar valores, confundir mensajes pertenecientes a sesiones diferentes o aceptar información antigua como si fuera nueva.

Comunicación segura punto a punto

EJERCICIO:

Alice y Bob quieren comunicarse de forma segura a través de un canal inseguro dónde atacantes activos pueden ver, modificar, e inyectar mensajes falsos. Ya hemos aprendido las principales primitivas y construcciones criptográficas, y como utilizarlas de forma segura.

Diseña un protocolo de comunicación segura describiendo el material criptográfico que deben tener precompartido, y como deben de interaccionar entre sí las primitivas criptográficas para establecer un canal seguro. Toma como premisa que un atacante no puede leer ni modificar el material criptográfico que está en el lado de Alice ni en el de Bob.

Modelos de ataque a protocolos de comunicación segura punto a punto

Hay tres principalmente, del más débil al más fuerte son:

El adversario en red: el adversario es capaz de escuchar las comunicaciones, modificarlas, e inyectar mensajes a su elección.

Filtrado de secretos temporales: El adversario es capaz de leer los secretos temporales generados en una sesión de comunicación

Corrupción total: El adversario puede leer todos los secretos en los dos extremos adicionalmente a lo anterior.

Metas de seguridad en protocolos de comunicación segura punto a punto.

Las metas de seguridad en los protocolos de comunicación seguros son muy diferentes a las utilizadas para los algoritmos criptográficos, ya que dependen mucho del contexto y de las capacidades del atacante:

Protección frente a replay: Un mensaje válido no puede reutilizarse, de manera que un atacante no pueda recolectar mensajes válidos, y enviarlos en un futuro para provocar una reacción en alguno de los dos extremos.

Orden y Contexto: Los mensajes están ligados a la sesión concreta del protocolo entre dos extremos dentro de una red de extremos, si intentas replicar la misma sesión entre dos extremos diferentes, debería de ser imposible.

Separación de claves: diferentes algoritmos criptográficos siempre deben de utilizar claves totalmente independientes, de manera que, aunque se comprometa la clave de un algoritmo, esto no afecte a las demás funcionalidades criptográficas.

Forward secrecy: La revelación actual de todo el material criptográfico en uno de los dos extremos, no debe de permitir descifrar conversaciones previas, de tal manera que si un atacante compromete un extremo en el momento  , todos los mensajes previos a  siguen permaneciendo protegidos.

Seguridad post-compromiso: Un sistema debe de ser capaz de recuperar la seguridad incluso después de que un atacante haya sido capaz de observar el estado criptográfico interno de uno de los extremos durante un instante de tiempo .

Aleatoriedad y nonces seguros: El protocolo dispone de un generador de números aleatorios seguro, y de una gestión de nonces responsable.

Autenticación mutua: Los dos extremos deben de ser capaces de autenticar de forma única a el otro extremo antes de iniciar la comunicación.

Control de claves de sesión: Ninguno de los dos extremos debe de ser capaz de elegir las claves de sesión utilizadas de forma totalitaria.

Public Key Infrastructure (PKI)

Una PKI (Public Key Infrastructure) es el marco formal matemático, normativo y procedimental que resuelve el problema fundamental de la criptografía asimétrica en canales abiertos: vincular de forma no repudiable una identidad verificada con una clave pública mediante firmas digitales emitidas por Autoridades de Certificación jerárquicas (CA).

Como hemos visto hasta ahora, en la criptografía asimétrica, dos partes generan un par de claves dónde la clave privada se mantiene en secreto, y la clave pública se distribuye libremente, el problema es que esta distribución de claves, si no se protege con otros mecanismos, un receptor no tiene ninguna garantía de que la clave pública de verificación de firma recibida pertenece a la entidad con la que quiere comunicarse.

Por ejemplo, cuándo un cliente pide la clave pública de verificación de firma al servidor para posteriormente hacer un DH autenticado, un adversario activo puede simplemente inyectar su propia clave pública, y después mandar al cliente mensajes falsificados que el cliente aceptará, tal que:

El cliente no podría hacer nada, y pensaría que los mensajes que el adversario le está mandando son verdaderos, ya que, al verificar su firma con la clave pública inyectada, el resultado siempre verificaría correctamente el mensaje. Este es el problema que PKI soluciona de la siguiente forma:

La raíz de una PKI son las autoridades de certificación (CA), Una autoridad de certificación es una entidad que todos los nodos de una red damos como fiable, esta posee un par de claves  correspondientes a un algoritmo de firma digital seguro , con las que firma y con ello autoriza certificados.

Un certificado no es más que un documento firmado digitalmente con una clave privada  correspondiente a una CA que vincula una clave pública  de un algoritmo de firma  , con una entidad. Es algo así como si la CA estuviera diciendo : “garantizo que esta clave pública del certificado pertenece a la identidad mencionada en el certificado”, y cualquiera con la clave pública  de la CA pudiera verificarlo con la verificación  del algoritmo de firma  usado para firmar el certificado.

De esta manera si un adversario intentara suplantar el certificado con la clave pública de la identidad correspondiente, y la firma de la CA, sucedería lo siguiente:

La CA es quién tiene la potestad de firmar certificados y con ello autorizar claves públicas asociadas a entidades. Cuando un servidor quiera poder ofrecer un servicio, lo primero que debe de hacer es ir a una CA, y pedirle un certificado que valide que la clave pública del servidor efectivamente pertenece al servidor.

Esto nos lleva a la muy obvia siguiente pregunta:

¿Y la CA como comparte su clave pública con los clientes?

Pues resulta que no necesita compartirla, ya que las claves públicas de las CAs más importantes suelen venir hardcodeadas en el software que utiliza el cliente para comunicarse con la red correspondiente, a esto se le llama un trust anchor o ancla de confianza (La mayoría de los sistemas operativos modernos tienen una base de datos con anclas de confianza de CAs raíz). Así que sí, SIEMPRE tiene que haber material criptográfico precompartido, lo que nos permite la infraestructura PKI es que este material sea el mínimo posible, ya que solo necesitas tener las claves públicas de verificación de firma de la CAs más importantes para poder comunicarte de forma segura con cualquier servidor que tenga un certificado legítimo.

Dentro de toda esta infraestructura, la clave más crítica, es la clave de firma privada de la CA. Ya que si un adversario consiguiera esta clave podría simplemente emitir un certificado válido de su clave pública, asociada a la identidad que el quisiera, con ello podría realizar ataques man in the middle con cualquier cliente ya que este no sería capaz de detectar que la clave pública que ha recibido no pertenece realmente al servidor con el que quiere establecer una comunicación.

En las redes PKI dónde hay un gran número de clientes y servidores, se deben de emitir muchos certificados, por lo que se establece lo que se conoce como una jerarquía de autoridades de certificados, la cual funciona de la siguiente manera:

CA raíz: Es el punto de confianza inicial de la infraestructura, su clave pública debe de ser conocida por todos los clientes, su certificado que contiene esta clave pública es autofirmado, por lo que sujeto y emisor son la misma entidad, este certificado es lo que llamaríamos trust anchor. Una CA raíz solo emite certificados de CAs intermedias durante ceremonias controladas.

CA intermedia: Tiene un certificado firmado por una CA raíz, y a su vez autoriza certificados de CAs emisoras, se suelen usar para segmentar la red (departamentos, entornos, equipos), de manera que si se filtra su clave privada, solo se rompe la confianza en una parte de la red, y así minimizar los costes de volver a establecer una cadena de confianza.

CA emisora: poseen un certificado firmado por una CA intermedia, y son las que hacen el trabajo cotidiano, estas están conectadas a la red siempre, y emiten certificados con su clave privada a los servidores que se lo pidan (páginas webs, usuarios, dispositivos IoT, aplicaciones, teléfonos móviles)

El formato de certificado más importante y estandarizado hoy en día es el llamado X.509, este contiene datos sobre:

Versión del formato X.509 (v1, v2 o v3).

Número de serie: identificador asignado por una CA que identifica de forma única el certificado dentro del conjunto de certificados emitidos por esta CA.

Algoritmo de firma del certificado (por ejemplo, ECDSA-secp256r1 with SHA256)

Nombre del emisor: identifica a la CA que emitió el certificado.

Periodo de validez: dos fechas, una indica a partir de que momento el certificado es válido, y otra indica cuándo caduca.

entidad que autentica: nombre de la identidad a la que el certificado autentica (una empresa, una organización, otra CA, un servidor, etc)

Algorítmo y clave pública de verificación de firma de la entidad que autentica el certificado.

Codificación del certificado (DER, PEM)

Extensiones de uso

Firma de la CA que emite el certificado

Por ejemplo, si en nuestro Linux mostramos el certificado de google.com, nos saldrá lo siguiente:

Esto sucede porque los certificados x.509 se suelen transmitir en formato PEM, que es una codificación en base64, si utilizamos un comando de alguna librería TLS como por ejemplo openSSL para decodificarlo, nos saldrá lo siguiente:

Como vemos la primera sección es la sección Data, esta contiene:

El número de versión del certificado X.509, en este caso versión 3.

El número de serie dentro de la CA que lo emitió

El algoritmo de firma: RSA con SHA-256 como función de hash.

Emisor: C=país, O= CA emisora (Google Trust Services en este caso), CN=nombre de la CA intermedia (WR2)

Periodo de validez del certificado

Sujeto al que le pertenece el certificado

Información de la clave pública del sujeto

Extensiones

Al final estaría la segunda sección que sería la firma del certificado:

TLS

El protocolo Transport Layer Security (TLS) es la raíz de toda la seguridad de internet ya que este protege las conexiones entre clientes y servidores, ya sea una página web, una aplicación de escritorio, una app móvil, un servidor de un videojuego, cualquiera basa su seguridad de comunicación en TLS. Sin TLS, internet simplemente no sería seguro.

TLS es agnóstico a la aplicación, esto significa que lo puedes usar tanto en servicios web, como en cualquier sistema dónde un ordenador necesita comunicarse con un servidor remoto. Por ejemplo, TLS se utiliza mucho en comunicaciones tipo IoT.

TLS es la S en las páginas webs tipo HTTPS, y el candado que aparece en la barra del navegador web que indica que la página web es segura. Inicialmente se creo para proporcionar una navegación segura en plataforma de compra on-line para proteger los datos personales del cliente, así como el número de su tarjeta de crédito, PIN, etc.

Para garantizar su adopción como estándar, TLS fue diseñado con una serie de requisitos fundamentales: eficiencia, interoperabilidad, extensibilidad y versatilidad. En primer lugar, debía ofrecer un rendimiento muy cercano al de una comunicación sin TLS, ya que una reducción significativa de la eficiencia podría desincentivar su uso al ralentizar aplicaciones y servicios web. Asimismo, el protocolo tenía que ser interoperable, permitiendo su ejecución en diferentes plataformas de hardware y sistemas operativos. También se concibió como un protocolo extensible, capaz de adaptarse a la incorporación de nuevos algoritmos criptográficos que pudieran surgir en el futuro. Por último, debía ser versátil, es decir, no estar vinculado a una aplicación específica, de modo que pudiera emplearse en una amplia variedad de servicios y entornos de comunicación.

TLS tiene su origen en el protocolo SSL, desarrollado por Netscape en 1995. Sin embargo, las primeras versiones de SSL presentaban importantes vulnerabilidades de seguridad, por lo que actualmente se considera obsoleto y se recomienda utilizar únicamente TLS. A lo largo de su evolución, TLS ha ido mejorando progresivamente: TLS 1.0 y 1.1 introdujeron avances respecto a SSL, pero seguían incorporando algoritmos y mecanismos considerados débiles, mientras que TLS 1.2 ofreció un mayor nivel de seguridad aunque con una configuración compleja y susceptible a errores. Para solucionar estas limitaciones, se desarrolló TLS 1.3, una versión que simplifica el diseño heredado, elimina funciones inseguras y mejora tanto la seguridad como el rendimiento y la eficiencia del protocolo, convirtiéndose en el estándar actual para las comunicaciones seguras en Internet.

TLS está compuesto de básicamente dos protocolos:

El “handshake” el cual es un intercambio de claves simétricas que establece las claves compartidas entre los dos extremos.

El “record protocol” que describe como utilizar esas claves compartidas para proteger los datos en tránsito.

TLS Handshake:

Durante el handshake de TLS 1.3, el cliente inicia la comunicación enviando un mensaje denominado ClientHello al servidor. En este mensaje indica los algoritmos de cifrado que admite, incluye una clave pública de Diffie-Hellman generada específicamente para la sesión, un valor aleatorio de 32 bytes y otros parámetros opcionales. Con esta información, el cliente solicita el establecimiento de una conexión segura y proporciona los datos necesarios para comenzar el intercambio criptográfico.

Al recibir el ClientHello, el servidor responde con un mensaje ServerHello que contiene, entre otros elementos, el algoritmo de cifrado seleccionado, su propia clave pública de Diffie-Hellman, un valor aleatorio, su certificado digital y una firma que autentica la información intercambiada. El cliente verifica la validez del certificado y la firma, calcula el secreto compartido mediante el algoritmo Diffie-Hellman y genera las claves simétricas de la sesión. Una vez completadas estas verificaciones y derivadas las claves de cifrado, ambas partes pueden comenzar a intercambiar datos de forma segura y cifrada. Cabe destacar que después del “msg2”, el cliente le manda un mensaje “finished” al servidor para que este sepa que ha acabado correctamente su parte del protocolo

Protocolo de comunicación (record protocol):

Una vez que el cliente y el servidor han completado el handshake, calculado un secreto compartido mediante Diffie-Hellman y derivado las claves criptográficas necesarias, comienza la fase de intercambio seguro de datos. A partir de este momento, toda la información intercambiada viaja cifrada y autenticada mediante algoritmos de cifrado simétrico, mucho más eficientes que los algoritmos de clave pública utilizados durante el establecimiento de la conexión.

TLS 1.3 simplifica considerablemente el diseño de versiones anteriores y restringe el número de suites criptográficas permitidas, eliminando algoritmos considerados inseguros o poco eficientes. Las suites soportadas por el estándar son las siguientes:

TLS_AES_128_GCM_SHA256

TLS_AES_256_GCM_SHA384

TLS_CHACHA20_POLY1305_SHA256

TLS_AES_128_CCM_SHA256

TLS_AES_128_CCM_8_SHA256

Cada suite está compuesta por dos elementos principales. El primero es el algoritmo AEAD (Authenticated Encryption with Associated Data) encargado de proporcionar simultáneamente confidencialidad e integridad de los datos. El segundo es una función hash, utilizada como componente fundamental en la derivación de claves (Key Derivation Function o KDF), la generación de códigos de autenticación (MAC) y determinados procesos de firma digital.

A diferencia de TLS 1.2, donde las suites criptográficas también especificaban el algoritmo de intercambio de claves y el método de autenticación, en TLS 1.3 estos elementos se negocian por separado. Esto simplifica el protocolo, reduce errores de configuración y facilita la incorporación de nuevos algoritmos criptográficos en el futuro.

La suite más extendida actualmente es TLS_AES_128_GCM_SHA256, ya que ofrece un excelente equilibrio entre seguridad y rendimiento. Aunque AES-256 proporciona una mayor longitud de clave, AES-128 sigue considerándose criptográficamente seguro frente a los ataques conocidos y suele presentar un menor coste computacional. Por este motivo, es la opción predeterminada en la mayoría de los navegadores web y servidores modernos.

Por otro lado, TLS_CHACHA20_POLY1305_SHA256 se ha convertido en una alternativa muy importante para dispositivos móviles y procesadores que no disponen de aceleración hardware para AES. En estos entornos puede ofrecer un rendimiento superior manteniendo un nivel de seguridad equivalente. Los algoritmos basados en CCM tienen una presencia mucho más limitada y suelen emplearse en dispositivos embebidos y entornos con restricciones de recursos, como aplicaciones relacionadas con el IoT.

Durante la transmisión, los datos de aplicación se dividen en registros (TLS Records). Cada registro es cifrado individualmente utilizando una clave de sesión y un valor único (nonce del AEAD elegido), además se incluye un contador para prevenir ataques de replay.

EJERCICIO:

Analiza las metas de seguridad de TLS respecto a el modelo de ataque “el adversario en red”

SOLUCION:

TLS 1.3 cumple de forma sólida la mayoría de las propiedades de seguridad exigidas a un protocolo de comunicaciones moderno. Protege frente a ataques de repetición mediante el uso de valores aleatorios, claves de sesión únicas y nonces que impiden reutilizar mensajes válidos. Asimismo, garantiza que los mensajes estén vinculados a una sesión concreta gracias a la derivación de claves a partir de información exclusiva de cada conexión. También implementa una estricta separación de claves mediante HKDF, de forma que las claves empleadas para cifrado, autenticación y otras funciones son independientes entre sí.

Además, TLS 1.3 proporciona Perfect Forward Secrecy mediante el uso obligatorio de intercambios efímeros Diffie-Hellman, lo que impide descifrar comunicaciones pasadas, aunque se comprometa posteriormente la clave privada del servidor. El protocolo también emplea generadores de números aleatorios criptográficamente seguros y una gestión robusta de nonces. En cuanto a la autenticación, garantiza la identidad del servidor y permite autenticación mutua mediante certificados cuando es necesario. Finalmente, las claves de sesión son el resultado de la contribución conjunta de cliente y servidor, evitando que una de las partes pueda imponerlas unilateralmente. Su principal limitación es que no ofrece una seguridad post-compromiso tan avanzada como la de algunos protocolos de mensajería modernos, aunque sí minimiza el impacto de una posible exposición de claves.

PSK-AKA

Un Pre Shared Key Authenticated Key Agreement (AKA) utiliza primitivas simétricas exclusivamente para establecer una clave de sesión, al solo utilizar primitivas simétricas, necesita si o sí tener una clave simétrica pre-compartida (Esta se suele llamar “PSK” de Pre Shared Key)

Un ejemplo de este tipo de protocolos es el utilizado en las redes móviles 4G/5G, funciona de la siguiente manera:

Como podemos observar, Alice necesitaría un generador de números aleatorios seguro paras generar de forma impredecible un valor aleatorio público  a partir del cual derivaría una clave de sesión  y un tag de verificación  . Ambos  y  son enviados a Bob, dónde este recalcula  y lo compara con el  recibido, si la comprobación es correcta calcula la clave de sesión , y calcula un tag de verificación el cual envia de vuelta a Alice. Alice comprueba que todo ha ido bien calculando internamente , y comparándolo con el  recibido. Después se comunican utilizando un algoritmo AEAD usando  como clave de este.

EJERCICIO:

Analiza el protocolo previamente descrito respecto a que metas de seguridad cumple.

EJERCICIO:

Modifica el protocolo previamente descrito usando solo criptografía simétrica para que cumpla el mayor número de metas de seguridad posible.

The Double Ratchet Algorithm

El Double Ratchet Algorithm es un protocolo criptográfico usado por apps de mensajería como WhatsApp o Signal que proporciona de la forma más segura posible tanto forward secrecy como seguridad post-compromiso. Actúa en la misma fase del “record protocol” de TLS, es decir, después de la autenticación mutua y el establecimiento de un secreto compartido.  Actualmente es de los protocolos de comunicación criptográficos más seguros que existen.

KDF-chain:

Double-Ratchet utiliza una KDF que debe comportarse como una PRF para formar una estructura criptográfica llamada KDF-chain. Utilizamos el término KDF-chain cuando parte del resultado de una función KDF se utiliza como clave de salida y otra parte se emplea para sustituir la clave KDF, que a su vez puede utilizarse con otra entrada.

Una KDF-chain tiene las siguientes propiedades:

Indistinguibilidad: las claves de salida “output key” parece claves aleatorias para un adversario que no tiene conocimiento de las “KDF keys”, incluso si el adversario puede controlar los “secret inputs”.

Forward Secrecy: Las claves de salida del pasado parecen aleatorias para un adversario que conoce la clave KDF en un momento dado.

Seguridad Post-Compromiso: Las claves de salida futuras parecen aleatorias para un atacante que conozca la clave del KDF en un momento dado, siempre que las entradas futuras hayan aportado suficiente entropía.

En una sesión de “Double Ratchet” entre Alicia y Bob, cada parte almacena una clave KDF para tres cadenas: una cadena raíz, una cadena de envío y una cadena de recepción (la cadena de envío de Alicia coincide con la cadena de recepción de Bob, y viceversa).

A medida que Alicia y Bob intercambian mensajes, también intercambian nuevas claves públicas de Diffie-Hellman, y los secretos de salida de Diffie-Hellman se convierten en las entradas de la cadena raíz. Las claves de salida de la cadena raíz se convierten en nuevas claves KDF para las cadenas de envío y recepción. A esto se le denomina “Diffie-Hellman Ratchet”.

Las cadenas de envío y recepción avanzan a medida que se envía y se recibe cada mensaje. Sus claves de salida se utilizan para cifrar y descifrar mensajes. A esto se le denomina “symmetric key Ratchet”.

Criptografía PQC

Para protegerse contra el riesgo que supone la computación cuántica, han desarrollado algoritmos de clave pública con seguridad resistente a ordenadores cuánticos- En 2017 el NIST inició un proceso para estandarizar algoritmos criptográficos postcuánticos, los cuales fueron anunciados como parte de un nuevo estándar en 2022.

Computadoras cuánticas

Aunque en teoría se podrían construir ordenadores cuánticos, no sabemos cuándo habrá un ordenador cuántico funcional, hoy en día el ordenador cuántico más potente es el “Condor” de IBM con un total de 1121 qubits inestables (análogo a los bits en un ordenador convencional). Para poder romper un algoritmo de criptografía de clave pública clásico como RSA necesitaríamos millones de qubits estables durante semanas, y parece ser que hoy en día estamos muy muy lejos de alcanzar ese punto.

La gran dificultad de construir ordenadores cuánticos radica en la dificultad de disponer de partículas extremadamente pequeñas que actúen como qubits. Dado que los qubits deben de ser tan pequeños, también son extremadamente frágiles. Deben mantenerse a temperaturas cercanas a los 0 grados Kelvin para mantenerse estables, e incluso a temperaturas cercanas a el cero absoluto, se degradan rápidamente y dejan de ser útiles.

Otro reto es el entorno, elementos como el calor y los campos magnéticos pueden afectar a el estado de los qubits y provocar errores de cálculo, en teoría es posible corregir estos errores, pero en la práctica resulta muy difícil de hacer ya que esta corrección requiere códigos cuánticos de corrección de errores que a su vez exige muchos más qubits adicionales.

Muchos expertos en la materia consideran que construir un ordenador cuántico es un reto del mismo calibre que llevar una nave espacial a Marte y establecer allí una colonia habitable. El punto es que a día de hoy no se sabe con ciencia cierta cuándo tendremos ordenadores cuánticos capaces de romper la criptografía asimétrica clásica.

Aun así, en los diferentes sistemas criptográficos desplegados, ya se está iniciando un proceso de migración hacía algoritmos postcuánticos, esto se debe a dos amenazas:

Los sistemas deben de estar migrados a criptografía postcuántica antes de que exista un ordenador cuántico capaz de romper los algoritmos clásicos.

Diferentes agencias de inteligencia están guardando grandes cantidades de datos cifrados con criptografía clásica con la esperanza de que en un futuro lejano podrán descifrar los datos gracias a un ordenador cuántico, esto es conocido como: “store now, decrypt later”.

El algoritmo de Shor

El algoritmo de Shor es un algoritmo cuántico que causa una aceleración exponencial cuando resuelve el problema de la factorización de números producto de dos primos, el logaritmo discreto, y el logaritmo discreto sobre curvas elípticas. No podrías resolver estos problemas de forma eficiente con un ordenador clásico, pero podrías con un ordenador cuántico y el algoritmo de Shor.

Esto significa que un ordenador cuántico podría romper todos los algoritmos cuya seguridad recae en los problemas anteriormente descritos, véase RSA, Finite Field Diffie-Hellman, y Elliptic-Curve Diffie-Hellman. En otras palabras, toda la criptografía asimétrica actual quedaría completamente rota.

Shor transforma los problemas mencionados previamente en la búsqueda del periodo de una función periódica, es decir, encontrar un valor  tal que  . Gracias a las propiedades de la computación cuántica el algoritmo puede determinar este periodo de forma eficiente. Una vez conocido el periodo, es posible derivar una solución para el problema original, ya sea el problema de la factorización o el logaritmo discreto.

El algoritmo de Groover

El algoritmo de Groover es otro algoritmo que proporciona una aceleración cuántica, tal que puede hacer una búsqueda en un conjunto de  elementos en un tiempo proporcional a  , mientras cualquier algoritmo tardaría un tiempo proporcional a .

Groover encuentre un valor  entre  posibles valores tal que  , y  para el resto de los valores. Si  valores cumplen , Groover encontrará la solución en un tiempo de  . Ahora considera el hecho de que  puede ser cualquier función, por ejemplo  sí y solo sí  es iguala a una clave simétrica secreta  tal que  para un par de plaintext-ciphertext conocidos, siendo  un cifrado.

En la práctica esto significa que, si utilizamos AES con claves de 128 bits, con un ordenador cuántico encontrarías la clave en un tiempo proporcional a  en vez de un tiempo proporcional a  que tendríamos con un ordenador clásico.

La solución es obvia, simplemente usar claves de AES de 256 bits para los que un ordenador cuántico necesitaría un tiempo proporcional a   para encontrar una clave  que cumpla .

Esto significa que la criptografía simétrica sigue siendo totalmente segura frente a ordenadores cuánticos siempre que se utilicen tamaños de clave seguros frente a la computación cuántica. Esto en la práctica nos requiere parametrizaciones que nos den una seguridad clásica de al menos 256 bits en los algoritmos de criptografía simétrica.

Criptografía asimétrica postcuántica

Como ya hemos demostrado previamente, mientras la criptografía simétrica con tamaños de clave adecuados sigue siendo segura contra ordenadores cuánticos, la criptografía asimétrica quedaría totalmente rota. Es por eso por lo que la criptografía postcuántica se centra en el diseño de algoritmos de clave pública que un algoritmo postcuántico no pueda romper. Estos substituirían a los algoritmos asimétricos que están desplegados actualmente cuya seguridad recae en problemas que el algoritmo de Shor en un ordenador postcuántico funcional puede resolver.

En el momento que estoy escribiendo esto hay 3 algoritmos estandarizados por el NIST, 2 de firma digital, y 1 de Key Encapsulation Mechanism (KEM):

ML-KEM: Module-Lattice KEM construido sobre el algoritmo CRYSTALS-Kyber es un KEM (una construcción criptográfica que se puede ver como un esquema de cifrado asimétrico para claves simétricas) basado en retículos modulares.

ML-DSA: Un esquema de firma también basado en retículos modulares y construido sobre el algoritmo CRYSTALS-Dilithium

SLH-DSA: Esquema de firma que basa su seguridad en las propiedades de una función de hash criptográfica.

También están estandarizados por otras entidades de estandarización, o recomendados:

FRODO-KEM: También es un esquema de encapsulación de claves que a diferencia de ML-KEM trabaja sin estructura matemática algebraica.

FN-DSA: También basado en retículos modulares, destaca por tener tamaños de clave más pequeños que ML-DSA consiguiendo un nivel de seguridad similar

XMSS: Al igual de SLH-DSA su seguridad se basa en funciones de hash criptográficas, pero es statefull, y tiene un límite de firmas por clave privada. Esta recomendada para esquemas criptográficos dónde la firma ocurre pocas veces, pero la verificación de la firma ocurre mucho.

