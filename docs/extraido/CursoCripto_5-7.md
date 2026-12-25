# CursoCripto_5-7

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

**05 Cifrados de Flujo**
**2**

## Diapositiva 3

**Generadores Pseudoaleatorios (PRGs):**
**Cifrados de Flujo**
**3**
**3**
**3**
**3**
**3**
**3**
- Previamente se han introducido la noción de seguridad perfecta o perfect secrecy, y se ha mostrado porque no es usable en el mundo real  (|K|≥|P|), debido a esto necesitamos llegar a un punto intermedio que nos permita cifrar mensajes de longitud arbitraria con claves de tamaños fijos y pequeños, facilitando la gestión de claves mientras el cifrado sigue siendo seguro.
- Recordemos el one-time pad mencionado previamente, dónde  , nos gustaría poder utilizarlo para cifrar mensajes, pero con claves mucho más pequeñas, así que la idea es usar una “seed” de tamaño  tal que, si el tamaño del mensaje es  , y  , podemos “estirar” la seed de manera que produzca un flujo de bits pseudoaleatorio a partir de la seed a el cual le haremos un xor bit a bit para cifrar el mensaje, y lo mismo para descifrarlo. Definido formalmente:

> 🗒️ **Notas:** 3

## Diapositiva 4

**Cifrados de Flujo**
**4**
**4**
**4**
**4**
**4**
**4**
- Dado un espacio de plaintext   igual al espacio de ciphertexts , un generador pseudoaleatorio  es un algoritmo eficiente determinista que mapea cadenas de bits  a cadenas de bits del conjunto . Por ello el tamaño del espacio de claves  será  con un espacio de claves definido por . Para cifrar con un PRG utilizaremos el mismo método que en el one time pad, tal que:
- Este one time pad modificado se llama cifrado de flujo o stream cipher. Dónde la función  es un PRG. Como el tamaño del espacio de claves es menor que el espacio de mensajes, ya sabemos que no podemos conseguir seguridad perfecta, aun así, sí conseguimos que este cifrado cumpla ciertas nociones de seguridad (dentro de ellas la seguridad semántica como la más importante), podremos asegurar que el cifrado de flujo es seguro.
**Pseudo Random Generator (PRG)**

> 🗒️ **Notas:** 4

## Diapositiva 5

**Cifrados de Flujo**
**5**
**5**
**5**
**5**
**5**
**5**
- Suponemos que  es una cadena de bits aleatoria de tamaño , y r es una cadena de bits verdaderamente aleatoria de tamaño , de forma intuitiva, si un atacante no es capaz de ver la diferencia entre  y r, entonces tampoco podría diferenciar el resultado de un cifrado de flujo, del resultado de un one time pad. Y como sabemos que el one time pad es seguro, el cifrado de flujo que utiliza  también debería de ser seguro. Al igual que con las PRFs y PRPs, definimos esto formalmente con teoría de juegos:
- Para  definimos como:
- Sea  un PRG:
- es un PRG seguro si para “ppt eff” adversario
**Definición PRG seguro**

> 🗒️ **Notas:** 5

## Diapositiva 6

**Cifrados de Flujo**
**6**
**6**
**6**
**6**
**6**
**6**
**es“insignificante”.**
**Definición PRG seguro**
**El adversario responde  si cree que el retador está usando un PRG, en otro caso**

> 🗒️ **Notas:** 6

## Diapositiva 7

- Sea   un PRG seguro dónde el espacio de salida es  , ¿son PRGs seguros las siguientes construcciones?:
**Ejercicios**
**7**
**7**
**7**
**7**
**7**
**7**

> 🗒️ **Notas:** 7

## Diapositiva 8

- Como ya hemos descubierto como usar un PRG para cifrar mensajes, he decidido utilizar un PRG seguro para cifrar directamente un plaintext haciendo:
- ¿Es esto seguro en la práctica?
**Ejercicios**
**8**
**8**
**8**
**8**
**8**
**8**

> 🗒️ **Notas:** 8

## Diapositiva 9

**Seguridad IND-CPA**
**Cifrados de Flujo**
**9**
**9**
**9**
**9**
**9**
**9**
- Tal y como hemos definido hasta ahora los cifrados de flujo, tendríamos los mismos problemas que teníamos con el one time pad, entre ellos que si se repite el flujo de bits generado por el PRG tomando una clave como semilla para cifrar dos mensajes tal que:
- y  , tendríamos que  lo cual haría al cifrado igual de inservible e inseguro que el two time pad.
- Por este y otros muchos motivos, usar simplemente la clave aleatoria como semilla en un PRG seguro no se considera un cifrado de flujo seguro que se pueda utilizar en la práctica, pero ¿Qué noción de seguridad es la mínima considerada para definir si un cifrado es seguro?
- En la práctica, decimos que un cifrado es capaz de mantener la confidencialidad de los mensajes que cifra si cumple la noción de seguridad IND-CPA (indistinguibilidad bajo ataque de texto plano elegido), vamos a formalizar esta definición:

> 🗒️ **Notas:** 9

## Diapositiva 10

**Seguridad IND-CPA**
**Cifrados de Flujo**
**10**
**10**
**10**
**10**
**10**
**10**
- Un cifrado definido matemáticamente sobre    es IND-CPA seguro sí para “ppt eff”:
- En  el retador cifra el primero de los dos mensajes que nos ha llegado
- En  el retador cifra el segundo de los dos mensajes que nos ha llegado
- El Adversario responde “el retador está cifrando el siempre el primer mensaje”, o “el retador está cifrando siempre el segundo mensaje, .
**es “insignificante”.**

> 🗒️ **Notas:** 10

## Diapositiva 11

**Seguridad IND-CPA**
**Cifrados de Flujo**
**11**
**11**
**11**
**11**
**11**
**11**
- Esta es una noción de seguridad mucho más estricta que las que estábamos viendo previamente, es trivial demostrar que ningún cifrado determinista puede ganar a un adversario eficiente en el juego definido previamente. Para conseguir IND-CPA tenemos dos opciones:
- Cifrado basado en nonces
- Cifrado aleatorizado

> 🗒️ **Notas:** 11

## Diapositiva 12

**Cifrado basado en nonces:**
**Cifrados de Flujo**
**12**
**12**
**12**
**12**
**12**
**12**
- Un nonce es un valor único que nunca se utiliza más de una vez con una misma clave, no hace falta que sea impredecible y se suele implementar como un contador o un valor aleatorio. Este es público y se puede o mandar en conjunto con el texto cifrado o sincronizarse el emisor y el receptor para ir utilizando los mismos nonces para los mismos mensajes.
- Un cifrado con nonces se define como:
- Nota: es importante recordar que el único requisito de un nonce es que NUNCA se puede repetir el mismo par  para cifrar dos mensajes.

> 🗒️ **Notas:** 12

## Diapositiva 13

**Cifrados de Flujo**
**13**
**13**
**13**
**13**
**13**
**13**
**Cifrado aleatorizado:**
- Usaremos un valor aleatorio  el cual sea generado de manera uniformemente aleatoria por una combinación de DRBG y TRNG , y lo usaremos para aleatorizar el texto cifrado tal que:
- Un cifrado aleatorizado se define como:
- Nota: a diferencia del cifrado basado en nonces, un cifrado aleatorizado tiene dos requisitos, el valor aleatorio  no se puede repetir para una misma clave  y adicionalmente el valor  tiene que ser impredecible por el adversario.
- Dicho esto, la mayoría de cifrados actuales están basados en nonces debido a su mayor facilidad de implementación como un contador y a sus menores requisitos ya que un nonce no necesita ser impredecible.

> 🗒️ **Notas:** 13

## Diapositiva 14

**Flujo de clave:**
**Cifrados de Flujo**
**14**
**14**
**14**
**14**
**14**
**14**
- Debido a las necesidades de seguridad IND-CPA, necesitaremos definir cifrados de flujo basados en nonces, estos algoritmos utilizan un PRG, un nonce , y una clave  para generar un flujo de clave (o key stream) tal que:
**De manera que:**
- Para cifrar:
- Se puede observar que las funciones para cifrar y descifrar son exactamente iguales simplemente cambiando el input entre el texto plano y el texto cifrado, es por ello que en muchas librerías criptográficas solo se utiliza una sola función “encrypt” en los algoritmos de cifrado de flujo tanto para cifrar como para descifrar.
**Para descifrar**

> 🗒️ **Notas:** 14

## Diapositiva 15

**Tipos de cifrado de flujo:**
**Cifrados de Flujo**
**15**
**15**
**15**
**15**
**15**
**15**
- Desde una perspectiva de alto nivel, en la vida real podríamos distinguir claramente entre dos tipos de cifrados de flujo:
- cifrados con estado, o statefull ciphers.
- cifrados basados en contadores.

> 🗒️ **Notas:** 15

## Diapositiva 16

**Tipos de cifrado de flujo:**
**Cifrados de Flujo**
**16**
**16**
**16**
**16**
**16**
**16**
- Los cifrados de flujo con estado interno van evolucionando un estado interno a medida que se genera el flujo de clave, el estado se inicializa con la clave  y un nonce , y luego se va llamando a una función de update que va actualizando el estado interno para producir los bits del flujo de clave que requiera el algoritmo para cifrar el plaintext. Cifrados como el RC4 o el Grain-128a son cifrados de flujo statefull.

> 🗒️ **Notas:** 16

## Diapositiva 17

**Tipos de cifrado de flujo:**
**Cifrados de Flujo**
**17**
**17**
**17**
**17**
**17**
**17**
- Por ejemplo, si cada función update generara 128 bits pseudoaleatorios, y quisiéramos cifrar un texto plano de 3x128 = 384 bits, inicializaríamos el estado interno con  y , y luego llamaríamos a la función update 3 veces para generar 384 bits pseudoaleatorios que usaríamos para cifrar el plaintext mediante un xor bit a bit.
- Para descifrar el ciphertext deberíamos tener otra estancia del estado interno previa, e ir haciéndola evolucionar con update según fuéramos recibiendo los bloques del texto cifrado, después haríamos de nuevo el xor bit a bit de los bits pseudoaleatorios generados con el ciphertext.

> 🗒️ **Notas:** 17

## Diapositiva 18

**RC4 en WEP1: un cifrado completamente roto**
**Cifrados de Flujo**
**18**
**18**
**18**
**18**
**18**
**18**
- RC4 era un cifrado de flujo “seguro” para la época que el protocolo WEP (Wired Equivalent Privacy) utilizó de forma incorrecta. El problema era que RC4 no tenía soporte nativo para nonces, a la vez que tenía una longitud de clave de 64 bits. Por lo que el protocolo metía el nonce de 24 bits de forma artificial tal que:
- Dejando 40 bits para la clave real, esto provocaba los siguientes problemas:
- El nonce era demasiado corto, y se repetía con frecuencia en redes con mucho tráfico.
- Una clave de 40 bits es fácil de romper por fuerza bruta incluso para lo estándares de cuándo se diseñó el protocolo.
- Un adversario podía ver los primeros 24 bits de la clave del cifrado, esto permitió hacer ataques como “FMS”.
- WEP utilizaba CRC-32 para verificar la autenticidad y integridad de datos, algoritmo que está diseñado para detectar errores accidentales, pero no modificaciones maliciosas.
- Como consecuencia, un adversario podía capturar tráfico de red, recopilar suficientes mensajes, y con análisis estadístico obtener la clave WEP y acceder a la red inalámbrica. Esto provocó numerosos hackeos de redes wifi ya que cualquier persona con el programa adecuado podía hackear un router WI-FI protegido con WEP.

> 🗒️ **Notas:** 18

## Diapositiva 19

**Cifrados de Flujo**
**19**
**19**
**19**
**19**
**19**
**19**
- Los cifrados de flujo basados en contadores producen bloques de flujo de tamaño fijo mediante el procesamiento de la clave , un nonce  y un contador  de manera que van evolucionando el contador y generando bloques de bits. Los cifrados de flujo de software modernos como el SALSA-20 o el CHACHA-20 utilizan este tipo de construcción.

> 🗒️ **Notas:** 19

## Diapositiva 20

**Cifrados de Flujo**
**20**
**20**
**20**
**20**
**20**
**20**
- Nota: El algoritmo de cifrado de flujo  normalmente esta implementado por debajo con una  dónde usamos como clave, y  como input, por ejemplo, si relacionamos la construcción anterior con las primitivas pseudoaleatorias que hemos aprendido, tenemos que realmente los cifrados de flujo en modo contador utilizan una PRF para generar bloques de bits pseudoaleatorios de manera que construimos un PRG a partir de una PRF, y un cifrado de flujo a partir de un PRG. Como podemos observar y reiterando lo mencionado previamente, la criptografía simétrica moderna se basa casi al completo en PRFs y PRPs. El tamaño de entrada de la PRF, el tamaño de salida de la PRF y el tamaño de clave deben de ser lo suficientemente grandes como para hacer los ataques de fuerza bruta no viables, esto actualmente en la práctica es de un espacio mínimo de

> 🗒️ **Notas:** 20

## Diapositiva 21

**Cifrados de Flujo**
**21**
**21**
**21**
**21**
**21**
**21**

> 🗒️ **Notas:** 21

## Diapositiva 22

**Salsa-20:**
**Cifrados de Flujo**
**22**
**22**
**22**
**22**
**22**
**22**
- Salsa20 es un cifrado de flujo diseñado por Daniel J. Bernstein en 2005.El algoritmo destaca por su simplicidad y velocidad. Está construido usando operaciones muy básicas para un procesador: sumas modulares, XORs y rotaciones de bits. Este tipo de diseño se conoce como ARX, por Addition, Rotation, XOR. Gracias a ello, Salsa20 es muy eficiente en software y no necesita instrucciones especiales de hardware para funcionar bien. Internamente organiza sus datos en una matriz de palabras de 32 bits y aplica repetidamente una función llamada quarter-round, que mezcla los valores hasta que el resultado parece aleatorio. La versión más conocida usa 20 rondas, de ahí el nombre Salsa20.
- Una curiosidad importante es que Salsa20 fue presentado al proyecto eSTREAM, una iniciativa europea que buscaba seleccionar cifrados de flujo modernos, rápidos y seguros. Salsa20 terminó siendo uno de los algoritmos más destacados de esa competición, especialmente por su rendimiento y claridad de diseño. Además, su estructura influyó directamente en ChaCha20, una variante posterior también diseñada por Bernstein, que modifica la función interna de mezcla para mejorar la difusión y facilitar ciertas implementaciones.
- Otra curiosidad es que Salsa20 tiene variantes como Salsa20/12 y Salsa20/8, que usan menos rondas para ganar velocidad a cambio de reducir el margen de seguridad. También existe XSalsa20, una extensión que permite usar nonces mucho más largos, lo que facilita evitar la reutilización accidental de nonce, uno de los errores más peligrosos en cifrados de flujo. En conjunto, Salsa20 es un ejemplo a seguir de cifrado moderno: pequeño, elegante, rápido y basado en una idea muy sencilla, pero con una mezcla interna suficientemente fuerte como para producir un flujo criptográficamente seguro. El diseño es tan elegante que su código cabe en 30 líneas:

> 🗒️ **Notas:** 22

## Diapositiva 23

**Salsa-20:**
**Cifrados de Flujo**
**23**
**23**
**23**
**23**
**23**
**23**
- Así como curiosidad, la mayoría de Ransomware y aplicaciones de cifrado end-to-end utilizan la variante CHACHA-20 del SALSA-20 por encima de otros cifrados estandarizados por el NIST como el AES.

> 🗒️ **Notas:** 23

## Diapositiva 24

- Dado el juego IND-CPA, definir un adversario  que gane el juego con probabilidad 1 para un cifrado determinista.
- Dado el cifrado de flujo con nonce definido como:
**Ejercicios**
**24**
**24**
**24**
**24**
**24**
**24**
**¿Qué propiedades debe de tener para ser seguro?**
- ¿Cómo haríamos el descifrado de ?
- ¿Qué ocurre si se reutiliza el mismo nonce con la misma clave?
- ¿La clave necesita ser secreta?
- ¿El nonce necesita ser secreto?
- ¿El nonce necesita ser generado de forma aleatoria e impredecible?
- ¿Qué tamaño mínimo debería tener la clave para ser seguro el esquema?
- ¿Qué tamaño mínimo debería tener el nonce para ser seguro el esquema?

> 🗒️ **Notas:** 24

## Diapositiva 25

**Ejercicios**
**25**
**25**
**25**
**25**
**25**
**25**
- Dado el cifrado de flujo definido en el ejercicio anterior, supón que SC está implementado con un PRG seguro y una combinación de nonce y clave que hacen que sea seguro.
**Demuestra que cumple la definición de seguridad de IND-CPA**
- ¿Es un cifrado OW-CPA?
- ¿Es un cifrado NM-CPA?
- Si repetimos el nonce para una misma clave, ¿sería OW-COA?
**Dado un cifrado de flujo con contador**
**¿Es paralelizable?**
- ¿Si substituimos la PRF interna por una PRP, sigue siendo seguro el esquema?
- ¿Que tamaño de entrada y de salida debe de tener la PRF como mínimo para que la construcción sea segura?
- ¿Si gestionamos el nonce con un valor generado uniformemente aleatorio, sería seguro el esquema?

> 🗒️ **Notas:** 25

## Diapositiva 26

**Ejercicios**
**26**
**26**
**26**
**26**
**26**
**26**
**Un servidor genera el siguiente mensaje antes de enviarlo:**
- cookie=<secreto>&dato=<entrada_usuario>
- El mensaje se comprime y posteriormente se cifra con SALSA-20 y un nonce aleatorio. Un atacante no conoce el valor de <secreto>, pero puede elegir arbitrariamente el valor de <entrada_usuario> y observar la longitud final del mensaje cifrado. Además, sabe que siempre se utiliza el mismo esquema de compresión y cifrado.
- Diseña una estrategia que permita al atacante recuperar el secreto.
- NOTA: Un algoritmo de compresión sin pérdidas, como LZ77 o DEFLATE, recorre el mensaje buscando secuencias de caracteres que ya hayan aparecido anteriormente y las sustituye por referencias más cortas a dichas repeticiones. Cuantas más coincidencias encuentre entre distintas partes del texto, menor será el tamaño del mensaje comprimido.

> 🗒️ **Notas:** 26

## Diapositiva 27

**06 Cifrados de Bloque**
**27**

## Diapositiva 28

**Cifrados de Bloque**
**28**
**28**
**28**
**28**
**28**
**28**
- Un cifrado de bloque al igual que cualquier cifrado, está compuesto de dos algoritmos  que son inversos respecto del otro, dónde  cifra y  descifra, también cumple la propiedad de cualquier cifrado:
- Si has seguido los temas anteriores, la definición de seguridad de un cifrado de bloque es lo mismo que la de cualquier cifrado, la salida del cifrado  debe de parecer aleatoria ante los ojos de un adversario eficiente que no conozca .
- Por ello, podemos afirmar que un cifrado de bloque seguro es exactamente lo mismo que una permutación pseudoaleatoria segura (PRP) dónde el tamaño de entrada y salida  es lo suficientemente grande como para ser un cifrado seguro.

> 🗒️ **Notas:** 28

## Diapositiva 29

**Cifrados de Bloque**
**29**
**29**
**29**
**29**
**29**
**29**
**Cifra tal que:**
**Descifra tal que:**
- Es tan simple como parece, al igual que en cualquier PRP, en un cifrado de bloque se cumple que  sin embargo, no se cumple que  en todos los casos.

> 🗒️ **Notas:** 29

## Diapositiva 30

**Cifrados de Bloque**
**30**
**30**
**30**
**30**
**30**
**30**
- Hay dos valores principalmente que caracterizan un cifrado de bloque, el tamaño de bloque y el tamaño de clave.
- Actualmente la mayoría de cifrados de bloque tienen 64 bits de tamaño de bloque o 128 bits con algunas excepciones contadas teniendo 256 bits. Pero ¿porque ese tamaño y no  o ?
- Es importante que los bloques de un cifrado por bloques no sean demasiado grandes para minimizar tanto la longitud del texto cifrado como el consumo de memoria. Los cifrados por bloques transforman primero los datos de entrada en una secuencia de bloques, lo que significa que para cifrar un mensaje de 16 bits cuando los bloques son de 128 bits, es necesario convertir el mensaje en un bloque de 128 bits para que el cifrado por bloques pueda procesarlo y devolver un texto cifrado de 128 bits.
- Cuanto más anchos son los bloques, mayor es esta sobrecarga. Para procesar un bloque de 128 bits, se necesitan al menos 128 bits de memoria. Los bloques de 64, 128 o incluso 512 bits son lo suficientemente cortos como para caber en los registros de la mayoría de las CPU o para implementarlos utilizando circuitos de hardware dedicados, lo que permite implementaciones eficientes en la mayoría de los casos. Sin embargo, los bloques más grandes (por ejemplo, de varios kilobytes de longitud) pueden tener un impacto notable en el coste y el rendimiento de las implementaciones.

> 🗒️ **Notas:** 30

## Diapositiva 31

**Cifrados de Bloque**
**31**
**31**
**31**
**31**
**31**
**31**
- Cuando la longitud de los textos cifrados o el consumo de memoria son críticos, es posible haya que utilizar bloques de 64 bits, ya que estos producen textos cifrados más cortos y consumen menos memoria. De lo contrario, son preferibles los bloques de 128 bits o más grandes, principalmente porque las CPU modernas suelen procesar los bloques de 128 bits de forma más eficiente que los de 64 bits y son más seguros.
- Pregunta: ¿Qué pasaría si utilizamos un cifrado de bloque con un tamaño de bloque demasiado pequeño, digamos 32 bits, y lo utilizamos en un esquema que debe tener seguridad OW-CPA?

> 🗒️ **Notas:** 31

## Diapositiva 32

**Cifrados de Bloque**
**32**
**32**
**32**
**32**
**32**
**32**
**Redes de Feistel**
- En 1970 un ingeniero que trabajaba en IBM llamado Horst Feistel diseñó un cifrado de bloque llamado “Lucifer” que funcionaba de la siguiente manera:
- Dividimos el input del cifrado de bloque en dos mitades de igual tamaño,  y
- Generamos con un algoritmo de Key Schedule  subclaves a partir de la clave inicial, estas subclaves se llaman  (round Keys)
- Intercambiamos los valores de  y
- Volvemos al paso 3, y repetimos  veces
- Concatenamos  y  y lo devolvemos como bloque de salida.
- Esta función se llama esquema de Feistel, es trivial observar que utiliza una  segura para construir un cifrado de bloque que actúa como una  segura. Como toda  segura también es una  segura si  es lo suficientemente grande, también se puede usar una  como función en la red de Feistel.

> 🗒️ **Notas:** 32

## Diapositiva 33

**Cifrados de Bloque**
**33**
**33**
**33**
**33**
**33**
**33**
**Redes de Feistel**

> 🗒️ **Notas:** 33

## Diapositiva 34

**Cifrados de Bloque**
**34**
**34**
**34**
**34**
**34**
**34**
**Redes de Feistel: DES**
- El algoritmo más famoso que utiliza una red de Feistel es el Data Encryption Standard (DES), el cual tiene un tamaño de clave  de 64 bits, sin embargo 8 de esos bits se utilizan como bits de paridad dentro de la definida, por lo cual el DES tiene un tamaño de espacio de clave real de  Esto equivale a  (72 cuatrillones) claves posibles, un espacio de clave que hoy en día es insuficiente y se puede romper por fuerza bruta.
- La elección de un tamaño de clave tan pequeño se debe a que cuándo el DES fue diseñado en los años 70, 72 cuatrillones parecían un número inalcanzable, esta afirmación se cayó a cachos cuándo en el año 1998 DES fue crackeado por fuerza bruta con un cluster de ASICs personalizados con un valor de 250.000 dólares en menos de 24 horas.

> 🗒️ **Notas:** 34

## Diapositiva 35

**Cifrados de Bloque**
**35**
**35**
**35**
**35**
**35**
**35**
**Redes de Feistel**
- Hoy en día hay muchos algoritmos seguros que utilizan una red de Feistel con claves de 128 bits o mayores: Twofish, CAST-256, Camellia… hoy la mayoría de cifrados de bloque suelen preferir las redes de permutación-substitución (SPN) frente a redes de Feistel debido a su mayor eficiencia, mejor difusión, y su diseño más flexible y matemáticamente analizable, aun así, las redes de Feistel siguen siendo completamente seguras y usables para construir cifrados de bloque.
- Pregunta: DES fue mejorado a Triple-DES dónde se hacen tres operaciones seguidas de DES para conseguir una seguridad computacional de  bits, ¿Por qué Doble DES con un tamaño de clave de 128 bits con 112 bits de seguridad, no tiene una seguridad computacional de  bits de seguridad.

> 🗒️ **Notas:** 35

## Diapositiva 36

**Cifrados de Bloque**
**36**
**36**
**36**
**36**
**36**
**36**
**Redes de Permutación-Substitución**
- Tal y como menciona el propio nombre, las redes de permutación-substitución consiguen dotar de confusión y difusión al cifrado mediante substituciones y permutaciones respectivamente.
- La substitución suele aparecer en las llamadas S-boxes que representan una operación altamente no lineal que transforman fragmentos de unos pocos bits (4 o 8 normalmente), de tal manera que los inputs y los outputs a las S-boxes deben de estar relacionados con ecuaciones muy complejas y altamente no lineales.

> 🗒️ **Notas:** 36

## Diapositiva 37

**Cifrados de Bloque**
**37**
**37**
**37**
**37**
**37**
**37**
**Redes de Permutación-Substitución**
- La permutación suele estar representada con rotaciones y multiplicaciones de matrices que mezclan los bits de forma lineal de tal manera que un cambio en un solo bit de entrada del input tiene una probabilidad de ½ de cambiar todos los bits del output individualmente.
- La clave, al igual que en el esquema de Feistel, se pasa de input a un algoritmo de Key Schedule que produce  round keys, las cuales son utilizadas una por ronda dentro de la red de permutación-substitución

> 🗒️ **Notas:** 37

## Diapositiva 38

**Cifrados de Bloque**
**38**
**38**
**38**
**38**
**38**
**38**
**Redes de Permutación-Substitución: AES**
- AES es el cifrado más utilizado del mundo. Antes de la adopción del AES, el cifrado estándar en uso era el DES, con su ridícula seguridad de 56 bits, así como la versión mejorada del DES conocida como Triple DES, o 3DES. Aunque el 3DES ofrece un mayor nivel de seguridad (112 bits de seguridad), es ineficiente porque la clave debe tener una longitud de 168 bits para conseguir 112 bits de seguridad, y es lento en software (el DES se creó para ser rápido en circuitos integrados, no en CPU convencionales). El AES soluciona ambos problemas. El NIST estandarizó el AES en 2000 como sustituto del DES, momento en el que se convirtió en el estándar de cifrado de facto a nivel mundial. La mayoría de los productos de cifrados comerciales actuales son compatibles con el AES, y la NSA lo ha aprobado para proteger información de top secret. (Algunos países prefieren utilizar sus propios cifrados, en gran parte porque no quieren usar un estándar estadounidense, pero el AES es, en realidad, más belga que estadounidense).

> 🗒️ **Notas:** 38

## Diapositiva 39

**Cifrados de Bloque**
**39**
**39**
**39**
**39**
**39**
**39**
**Redes de Permutación-Substitución: AES**
- AES opera sobre bloques de 128 bits organizados como una matriz interna de 4×4 bytes llamada state; a partir de una clave de 128, 192 o 256 bits genera subclaves mediante el key schedule y aplica 10, 12 o 14 rondas respectivamente. Tras una ronda inicial de AddRoundKey (XOR entre el estado y la subclave correspondiente), cada ronda transforma el estado con SubBytes, donde cada byte se sustituye usando una S-box no lineal; ShiftRows, que desplaza cíclicamente las filas para dispersar bytes entre columnas; MixColumns, que mezcla cada columna mediante operaciones en el campo finito GF(2⁸) para aportar difusión; y otra vez AddRoundKey. La última ronda omite MixColumns. En conjunto, AES combina sustitución no lineal, permutación, mezcla algebraica y XOR con subclaves para que pequeños cambios en la clave o en el texto claro produzcan cambios aparentemente aleatorios en el texto cifrado.

> 🗒️ **Notas:** 39

## Diapositiva 40

**Cifrados de Bloque**
**40**
**40**
**40**
**40**
**40**
**40**
**Redes de Permutación-Substitución: AES**
- AES es tan seguro como un cifrado de bloque de 128 bits puede ser a nivel teórico, y se espera que nunca pueda ser roto por criptoanálisis. AES es seguro fundamentalmente porque todos los bits de output dependen de todos los bits de input de una forma pseudoaleatoria y compleja dependiente de la clave.
- Aun así, no hay prueba formal de que AES sea inmune a todos los ataques posibles (no la hay de ningún cifrado de bloque como tal) ya que no sabemos cuáles son todos los ataques posibles. Pero muchos científicos y criptoanalistas han intentado romper AES y han fallado catastróficamente, por ello hay muchas cosas de las que un criptógrafo se tiene que preocupar cuando aplica criptografía, pero la seguridad del AES no es una de ellas.

> 🗒️ **Notas:** 40

## Diapositiva 41

**Cifrados de Bloque**
**41**
**41**
**41**
**41**
**41**
**41**
**Modos de operación de cifrados de bloque**
- Hasta ahora hemos definido un cifrado de bloque como una permutación pseudoaleatoria segura parametrizada por una clave. Sin embargo, toda PRP opera sobre un dominio de tamaño fijo: en el caso de AES, por ejemplo, el tamaño de bloque es de 128 bits, es decir,. Esto plantea una limitación inmediata: por sí solo, AES únicamente permite transformar bloques de exactamente 128 bits. Entonces, ¿cómo podemos cifrar mensajes de longitud arbitraria, como archivos, comunicaciones de red o bases de datos completas?
- La respuesta está en los modos de operación de los cifrados de bloque. Un modo de operación define cómo aplicar repetidamente una primitiva de cifrado de bloque para proteger mensajes de tamaño variable. En otras palabras, mientras que un cifrado de bloque nos proporciona una transformación segura para un único bloque, el modo de operación determina cómo encadenar, combinar o autenticar múltiples bloques para construir un esquema de cifrado práctico.

> 🗒️ **Notas:** 41

## Diapositiva 42

**Cifrados de Bloque**
**42**
**42**
**42**
**42**
**42**
**42**
**Modos de operación de cifrados de bloque**
- Es importante subrayar que, en criptografía aplicada, la seguridad del cifrado de bloque como primitiva rara vez es el punto débil. El verdadero peligro suele aparecer en la elección, implementación y despliegue del modo de operación. Estos modos son extremadamente sensibles a detalles aparentemente menores: reutilizar un IV o nonce, emplear padding de forma incorrecta, revelar diferencias de error, no autenticar el ciphertext o confundir confidencialidad con integridad puede convertir un sistema aparentemente seguro en uno completamente vulnerable.
- La historia de la criptografía aplicada está llena de ejemplos donde no falló el cifrado de bloque subyacente, sino su modo de uso. El modo CBC, por ejemplo, fue protagonista de ataques reales contra TLS, como BEAST, que explotaba IVs predecibles en TLS 1.0, y Lucky13, un ataque de canal lateral basado en diferencias de tiempo al procesar padding y MACs en suites CBC; ambos mostraron que incluso pequeñas sutilezas en el protocolo podían permitir la recuperación de información sensible.  De forma similar, los ataques de tipo padding oracle han afectado durante años a implementaciones reales de CBC, permitiendo a un atacante aprender información del plaintext observando errores, tiempos de respuesta o comportamientos distintos del servidor.

> 🗒️ **Notas:** 42

## Diapositiva 43

**Cifrados de Bloque**
**43**
**43**
**43**
**43**
**43**
**43**
**Modos de operación de cifrados de bloque: ECB**
- El modo ECB (Electronic Codebook Mode) es la elección que sería más obvia, simplemente dividimos un plaintext  en bloques  dónde cada bloque tiene un tamaño equivalente al tamaño de bloque del cifrado que vayamos a utilizar, y procesamos cada bloque independientemente calculando:
- Visualmente se vería tal que:

> 🗒️ **Notas:** 43

## Diapositiva 44

**Ejercicios**
**44**
**44**
**44**
**44**
**44**
**44**
**¿Es ECB paralelizable?**
- ¿Es ECB OW-CPA?
- ¿Es ECB IND-CPA?
- ¿Es ECB NM-KPA?

> 🗒️ **Notas:** 44

## Diapositiva 45

**Cifrados de Bloque**
**45**
**45**
**45**
**45**
**45**
**45**
**Modos de operación de cifrados de bloque: CBC**
- El modo CBC (Cipher Block Chaining) es como el ECB, pero con un pequeño reajuste que marca una gran diferencia, en vez de cifrar el bloque número  como:  , lo ciframos como:  dónde   es el bloque que ha sido cifrado previamente. Cuando ciframos el primer bloque, no tenemos un bloque previo cifrado, por lo que usaremos un vector de inicialización (IV) tal que: , el cifrado funciona como se muestra en la siguiente figura:

> 🗒️ **Notas:** 45

## Diapositiva 46

**Ejercicios**
**46**
**46**
**46**
**46**
**46**
**46**
**¿Cómo descifraríamos con CBC?**
- ¿Es CBC paralelizable?
- Si en una transmisión de mensaje cifrado con CBC se pierde un bloque, ¿Cuántos bloques de texto plano perderíamos?
- ¿Qué tamaño debe de tener el IV?
- ¿Es CBC OW-CPA con el IV fijo a un aleatorio e impredecible?
- ¿Es CBC OW-CPA con el IV fijo a un valor constante?
- ¿Es CBC NM-KPA?
- ¿Es CBC IND-CPA con el IV fijo a un valor contante?
- ¿Es CBC IND-CPA con el IV como un valor aleatorio e impredecible?
- ¿Es CBC IND-CPA con el IV fijo a un contador que asegura un IV único de forma determinista?

> 🗒️ **Notas:** 46

## Diapositiva 47

**Cifrados de Bloque**
**47**
**47**
**47**
**47**
**47**
**47**
- ECB y CBC: cifrando mensajes cuya longitud no es múltiplo de el tamaño de bloque
- El problema de los modos ECB y CBC es que el último bloque no tiene porque se múltiplo del tamaño de bloque del cifrado de bloque subyacente. Por ejemplo, si un plaintext tiene 20 bytes de tamaño, el primer bloque lo cifraríamos sin problema al ser 16 bytes, pero ¿qué haríamos con los 4 bytes restantes? Lo más intuitivo sería padearlo todo a ceros, pero entonces ¿cómo podríamos diferenciar este texto cifrado de uno de 32 bytes dónde los últimos 12 bytes son todo ceros?, para solucionar este problema, hay dos métodos estandarizados:
- Padding
- Ciphertext-Stealing

> 🗒️ **Notas:** 47

## Diapositiva 48

**Cifrados de Bloque**
**48**
**48**
**48**
**48**
**48**
**48**
- ECB y CBC: cifrando mensajes cuya longitud no es múltiplo de el tamaño de bloque: Padding
- El padding definido en el estándar PKCS#7 es tan simple como: si queda 1 byte por rellenar en el último bloque, poner ese byte al valor 0x01. Si quedan 5 bytes, poner los 5 bytes a los valores 0x05. Si quedan 13 bytes por rellenar, poner los 13 bytes a los valores 0x0D.
- Hay una excepción, y es que, si el último bloque es múltiplo del tamaño de bloque, hay que añadir un bloque entero con todos los bytes en el valor 0x00.
- Cuando hay que descifrar, simplemente se descifra como se haría siempre en ECB/CBC, y se comprueba que el padding es correcto. Algo negativo de el padding es que incrementa el tamaño del ciphertext respecto del plaintext en como mínimo 1 byte, y como máximo n bytes igual al tamaño de bloque del cifrado subyacente.

> 🗒️ **Notas:** 48

## Diapositiva 49

**Cifrados de Bloque**
**49**
**49**
**49**
**49**
**49**
**49**
- ECB y CBC: cifrando mensajes cuya longitud no es múltiplo de el tamaño de bloque: Padding
- Un descifrado con padding nunca debe de devolver al atacante la información de si el padding del plaintext es válido. Si lo hace hay un ataque tipo CCA llamado padding oracle attack que hace fallar al cifrado espectacularmente:

> 🗒️ **Notas:** 49

## Diapositiva 50

**Cifrados de Bloque**
**50**
**50**
**50**
**50**
**50**
**50**
- ECB y CBC: cifrando mensajes cuya longitud no es múltiplo de el tamaño de bloque: Ciphertext Stealing
- Ciphertext Stealing (CTS) permite cifrar mensajes cuya longitud no es múltiplo del tamaño de bloque sin añadir padding, modificando únicamente los dos últimos bloques: primero se cifra el penúltimo bloque normalmente para obtener un bloque intermedio; después, el último bloque parcial se completa con una parte de para formar un bloque completo que sí puede cifrarse, y finalmente el propio se divide entre los dos últimos bloques de salida (uno completo y otro parcial), de modo que el ciphertext total tiene exactamente la misma longitud que el plaintext y no requiere padding, manteniendo la estructura básica de CBC pero “robando” bits del bloque anterior para completar el último.

> 🗒️ **Notas:** 50

## Diapositiva 51

**Cifrados de Bloque**
**51**
**51**
**51**
**51**
**51**
**51**
**Modos de operación de cifrados de bloque: CTR**
- El modo CTR (Counter mode) apenas puede parecerse un cifrado por bloques, ya que básicamente coge la construcción de cifrado de flujo por contador, y substituye su PRF segura por una PRP segura actuando como un cifrado de bloque.
- En el modo CTR el algoritmo de cifrado por bloques no transforma los datos de texto plano. En su lugar, cifra bloques compuestos por un contador y un IV. Un contador es un número entero que se incrementa para cada bloque. No debe haber dos bloques que utilicen el mismo contador dentro de un mensaje, pero diferentes mensajes pueden utilizar la misma secuencia de valores de contador (1, 2, 3, . . .). El IV debe de estar implementado como un nonce, que es un número que se utiliza solo una vez por clave y es el mismo para todos los bloques.
- Para descifrar un ciphertext, como el XOR es biyectivo, simplemente tenemos que realizar exactamente la misma operación, pero haciendo XOR de cada bloque de ciphertext con la salida correspondiente de la PRP.

> 🗒️ **Notas:** 51

## Diapositiva 52

**Cifrados de Bloque**
**52**
**52**
**52**
**52**
**52**
**52**
**Modos de operación de cifrados de bloque: CTR**

> 🗒️ **Notas:** 52

## Diapositiva 53

**Ejercicios**
**53**
**53**
**53**
**53**
**53**
**53**
**¿Es CTR paralelizable?**
- ¿CTR requiere un esquema de padding o ciphertext stealing?
- ¿Cuál es el número de mensajes que se puede cifrar en CTR con una clave?
- ¿Se necesita  para implementar el modo?
- ¿Si en vez de  usáramos  para construir el CTR, sería igual de seguro?
- ¿Es CTR IND-CPA con el IV fijo a un valor contante?
- ¿Es CTR IND-CPA con el IV aleatorio?
- ¿Es CTR IND-CPA con el IV implementado como un contador determinista?
- ¿Es mejor implementar el IV como un contador o como un valor aleatorio? ¿Se podrían combinar ambas opciones?
- ¿Es CTR NM-KPA?
- ¿Es CTR OW-KPA con IV fijo y constante?
- ¿Es CTR OW-COA con IV fijo y constante?

> 🗒️ **Notas:** 53

## Diapositiva 54

**Ejercicios: Infinite Garble Extension**
**54**
**54**
**54**
**54**
**54**
**54**
- En la empresa de Telegram, han decidido crear su propio modo de cifrado de bloque que aseguran que a diferencia de los modos ECB, CBC Y CTR, es un modo que cumple la meta de seguridad de no maleabilidad. Funciona de la siguiente manera:

> 🗒️ **Notas:** 54

## Diapositiva 55

**Ejercicios: Infinite Garble Extension**
**55**
**55**
**55**
**55**
**55**
**55**
- y  son dos vectores de inicialización de 128 bits que se generan de forma aleatoria e impredecible, la clave  es de 128 bits y se elige de forma uniformemente aleatoria. La PRP elegida es AES.
- Un bando ha decidido implementar este esquema de cifrado que dice garantizar la no maleabilidad para que un cliente pueda mandar una transacción a un banco, y este la haga efectiva. Un adversario ha interceptado un plaintext y su ciphertext correspondiente de un tal Javier, el plaintext de 32 bytes (en ASCII) es el siguiente: “pagar_284427_euros_a_Juan_mañana”. Explica porque un tal Luis acaba de recibir 999999 euros y Javier está muy enfadado.

> 🗒️ **Notas:** 55

## Diapositiva 56

**Cifrados de Bloque**
**56**
**56**
**56**
**56**
**56**
**56**
**Seguridad IND-CCA**
- Un cifrado ε, definido matemáticamente sobre    es IND-CCA seguro sí para “eff” :
- En  el retador cifra el primero de los dos mensajes de la IND-CCA query.  En  el retador cifra el segundo de los dos mensajes de la IND-CCA query.
- El adversario devuelve  si piensa que el retador está cifrando el primer plaintext, y  si piensa que el retador está cifrando el segundo plaintext. Finalmente:
**es “insignificante”.**

> 🗒️ **Notas:** 56

## Diapositiva 57

**07 Funciones resumen (funciones hash)**
**57**

## Diapositiva 58

**Funciones resumen**
**58**
**58**
**58**
**58**
**58**
**58**
- Hasta ahora hemos estudiado esquemas de cifrado que alcanzan seguridad IND-CPA y hemos explicado por qué no es posible lograr resistencia frente a ataques CCA sin incorporar mecanismos de integridad en el texto cifrado.
- A partir de este punto dejaremos momentáneamente de lado los cifrados para centrarnos en otras construcciones criptográficas que, a diferencia de estos “orientados a garantizar la confidencialidad”, se enfocan en proporcionar integridad y autenticidad.
- En este tema nos centraremos en las funciones resumen o función hash. Al contrario de un PRG que genera un flujo de bits largo a partir de una semilla corta, las funciones de hash cogen un string de bits largo, y generan una salida de bits corta llamada hash.

> 🗒️ **Notas:** 58

## Diapositiva 59

**Funciones resumen**
**59**
**59**
**59**
**59**
**59**
**59**
- Una función hash  está definida matemáticamente sobre  siendo  todo el conjunto de mensajes de entrada a la función posibles, y siendo  todo el conjunto de hashes posible. Dónde  es una función eficiente tal que:
- El mensaje m puede tener una longitud de 0 a infinitos bits, en cambio el hash resultando de  tiene un tamaño fijo de bits en el espacio  , siendo  la longitud fija de los hashes resultantes de aplicar  a cualquier mensaje .
- Nota: No todas las funciones de hash son seguras criptográficamente hablando, por ejemplo, las que se utilizan en estructuras de datos como mapas de hash están diseñadas priorizando la eficiencia, y no la seguridad. En este tema nos centraremos únicamente en las funciones de hash criptográficas

> 🗒️ **Notas:** 59

## Diapositiva 60

**Funciones resumen**
**60**
**60**
**60**
**60**
**60**
**60**
**Seguridad de una función de hash**
- Las nociones de seguridad de una función resumen son muy diferentes a las utilizadas en los cifrados dónde buscábamos propiedades como la indistinguibilidad o la no maleabilidad. Esto se debe a que las funciones de hash en criptografía se usan mayoritariamente como primitiva subyacente a otras construcciones criptográficas para garantizar la integridad de los datos.
- Por ello la seguridad de una función hash se basará mayoritariamente en la impredecibilidad de sus salidas, en las siguientes secciones definiremos esto formalmente.
- En el modelo de ataque un adversario siempre puede evaluar el resultado de aplicar una función de hash a un mensaje, ya que estas no tienen clave, y su diseño es público.
- Las metas de seguridad son:
- Resistencia a preimágenes
- Resistencia a segundas preimágenes
- Resistencia a colisiones

> 🗒️ **Notas:** 60

## Diapositiva 61

**Funciones resumen**
**61**
**61**
**61**
**61**
**61**
**61**
**Resistencia a preimágenes**
- Una preimagen de un hash  es cualquier mensaje  que cumpla la propiedad de que . Por ello la resistencia a preimágenes describe la seguridad que nos garantiza una función de hash  de que dado cualquier hash aleatorio , un adversario “ppt eficiente” no va a ser de encontrar una preimagen  de ese hash.
- Cuando hablamos de encontrar una preimagen de un hash, no estamos hablando de invertir un hash, esto es de hecho imposible aún con una capacidad de computación infinita. Por ejemplo, dado una función de hash  dónde  , aplicamos  sobre un mensaje aleatorio, y nos da de resultado:
- Aún si existe un adversario ficticio con una capacidad de cómputo ilimitada, no sería capaz de determinar el mensaje aleatorio que produce ese hash solo con la información de cuál es el hash, debido a que hay infinitos mensajes que producen ese hash ya que el espacio de  es infinito. El adversario con capacidad de cómputo ilimitada encontraría infinitos mensajes  entre los cuales probablemente uno sería el mensaje aleatorio elegido inicialmente, pero el adversario sería incapaz de saber cuál de todos los mensajes que cumplen  es el mensaje que inicialmente hemos elegido.

> 🗒️ **Notas:** 61

## Diapositiva 62

**Funciones resumen**
**62**
**62**
**62**
**62**
**62**
**62**
**Resistencia a preimágenes**
- Por ejemplo, hay  posibles hashes para una función  dónde   lo que es equivalente a , pero si estamos operando sobre mensajes de 2048 bits (dónde hay  mensajes posibles, significaría que de media cada  de 256 bits, tendrá de media  preimágenes de 2048 bits cada una, buena suerte encontrando el mensaje original, solo por referencia el número de átomos en el universo observable se estima en .

> 🗒️ **Notas:** 62

## Diapositiva 63

**Funciones resumen**
**63**
**63**
**63**
**63**
**63**
**63**
**Resistencia a preimágenes**
- Una función de hash  se considera resistente a preimágenes si dado un hash  es computacionalmente difícil encontrar un mensaje  tal que  , esto significa que   que realiza  consultas, la ventaja debe de ser despreciable, tal que:
- Esto significa que dado un hash  , ningún adversario “ ppt eficiente” puede encontrar una preimagen con probabilidad significativamente mayor que fuerza bruta. Si  tiene un espacio de salida  y realiza  intentos, la probabilidad de éxito aproximada será:

> 🗒️ **Notas:** 63

## Diapositiva 64

**Funciones resumen**
**64**
**64**
**64**
**64**
**64**
**64**
**Resistencia a segundas preimágenes**
- Una función hash  se considera resistente a segunda preimagen si dado un mensaje , es computacionalmente difícil encontrar otro mensaje  tal que
- Formalmente todo  eficiente, la siguiente ventaja debe de ser despreciable:
- Esto significa que dado un mensaje concreto , ningún adversario “ppt eficiente” puede encontrar otro mensaje  con el mismo hash que  con probabilidad significativamente mejor que fuerza bruta. Para una  con un espacio de salida , un adversario que realiza  intentos, tendrá una probabilidad de éxito aproximada de:

> 🗒️ **Notas:** 64

## Diapositiva 65

**Funciones resumen**
**65**
**65**
**65**
**65**
**65**
**65**
**Resistencia a segundas preimágenes**
- Da igual que  sea, toda función hash criptográfica cumple que  donde  suele tener tamaño infinito, por ello siempre habrá colisiones debido a el principio del palomar. El cual dice si hay  agujeros,  palomas, y , siempre habrá al menos un agujero con dos palomas.

> 🗒️ **Notas:** 65

## Diapositiva 66

**Funciones resumen**
**66**
**66**
**66**
**66**
**66**
**66**
**Resistencia a colisiones**
- Aunque las colisiones sean inevitables, deben de ser computacionalmente difíciles de encontrar en una función de hash  criptográfica. Por ello un adversario no debería de ser capaz de encontrar dos mensajes . Una función hash  se considera resistente a colisiones si  eficiente, la siguiente ventaja debe de ser despreciable:
- Esto significa que dada una función de hash , ningún adversario “ppt eficiente” puede encontrar dos mensajes que se mapeen al mismo hash con probabilidad significativa. Si  tiene un espacio de salida  y un adversario realiza  intentos, la probabilidad de éxito viene definida por la paradoja del cumpleaños, y será aproximadamente de:

> 🗒️ **Notas:** 66

## Diapositiva 67

**Ejercicios**
**67**
**67**
**67**
**67**
**67**
**67**
**¿Qué es más fácil encontrar, primeras preimágenes o segundas preimágenes?**
- ¿Cómo encontrarías una segunda preimagen de una función hash que no tiene resistencia a preimágenes, y dónde   ?
- ¿Una función con resistencia a colisiones, implicará resistencia a segunda preimagen?
- ¿Qué seguridad de resistencia a preimágenes tendrá un hash criptográfico seguro
- dónde ?, ¿y de segundas preimágenes?, ¿y de resistencia a colisiones?

> 🗒️ **Notas:** 67

## Diapositiva 68

**Funciones resumen**
**68**
**68**
**68**
**68**
**68**
**68**
**Construcciones**
- Para hashear un mensaje , todas las construcciones modernas simplemente dividen  en  bloques, y los procesan de manera secuencial uno por uno usando el mismo algoritmo, actualmente hay principalmente dos construcciones:
- La construcción Merkle-Damgård (MD5, SHA-0, SHA-1, SHA-256, SHA-512)
- Funciones esponja (SHA-3, BLAKE-2, Ascon-hash256)

> 🗒️ **Notas:** 68

## Diapositiva 69

**Funciones resumen**
**69**
**69**
**69**
**69**
**69**
**69**
**Construcciones: Merkle-Damgård**
- La mayoría de las funciones de hash estandarizadas hasta el 2010 se basaban la construcción M-D: MD4, MD5, SHA-1, SHA-2 (SHA256 y SHA512), RIPEMD. Esta construcción simplemente divide un Mensaje de  bits en bloques de  bits, y los va procesando tal que:

> 🗒️ **Notas:** 69

## Diapositiva 70

**Funciones resumen**
**70**
**70**
**70**
**70**
**70**
**70**
**Construcciones: Merkle-Damgård**
- es una constante llamada IV (construida como un nothing up my sleeve number o número sin nada bajo la manga),  Son los valores cadena y  es el valor del hash final . El tamaño de bloque viene determinado por la construcción concreta al igual que en los cifrados de bloque, por ejemplo, en SHA256 es de 512 bits, y en SHA512 es de 1024 bits.
- Las funciones de compresión utilizadas en funciones de hash criptográficas están basadas en  debido a que esta es la forma más simple de construirlas. Esto es debido a que una   no puede tener una colisión al ser biyectiva, por lo que nos aseguramos una buena resistencia a colisiones. La construcción más común es la

> 🗒️ **Notas:** 70

## Diapositiva 71

**Funciones resumen**
**71**
**71**
**71**
**71**
**71**
**71**
**Construcciones: Merkle-Damgård: Davies-Meyer**
- El mensaje  actúa como la clave dentro de la , y  actúa como el bloque de plaintext. Siempre que la  sea segura y suficientemente grande, la función de compresión resultante será resistente a colisiones y a preimágenes.
- En caso de que un mensaje  no tenga un tamaño múltiplo del tamaño de bloque de un hash tipo Merkle–Damgård , habrá que usar un padding al igual que en los modos de cifrado de bloques ECB o CBC. Este padding garantiza que dos mensajes distintos den siempre dos hashes diferentes.
- Viene definido matemáticamente como:

> 🗒️ **Notas:** 71

## Diapositiva 72

**Ejercicios**
**72**
**72**
**72**
**72**
**72**
**72**
- ¿Por qué la construcción de Davies-Meyer definida como  sería insegura si quitamos el XOR del final?
- Supón que dos mensajes distintos producen una colisión en una construcción Merkle–Damgård con padding adecuado. ¿Podemos obtener de ahí una colisión para la función de compresión subyacente?
- En una construcción Merkle–Damgård con salida de  bits, si encontrar una colisión cuesta aproximadamente  ¿cuánto cuesta construir una multicolisión de  mensajes?
- Si instanciamos Davies-Meyer usando AES-256 como PRP tal que:¿Qué nivel de seguridad frente a colisiones podemos esperar? ¿Y frente a preimágenes? ¿Es seguro usar AES como PRP en este caso?
- Dado un mensaje desconocido , un adversario conoce  (post_padding), y , ¿con que ventaja podría un adversario calcular ? teniendo en cuenta que  usa una construcción Merkle–Damgård.

> 🗒️ **Notas:** 72

## Diapositiva 73

**Funciones resumen**
**73**
**73**
**73**
**73**
**73**
**73**
**Construcciones: función esponja**
- Las funciones esponja utilizan una permutación en vez de una función de compresión y una PRP. En vez de usar la PRP para mezclar bits del mensaje con el estado interno de la función de hash, las funciones esponja simplemente hacen un XOR.
- Las funciones esponja no son solo más simples que la construcción M-D, también son más versátiles. Se pueden usar para crear XOF (funciones de salida extensible), PRGs, DRBGs, cifrados de flujo, PRFs, e incluso cifrados autenticados.
- Estándares como el SHA-3 (función hash que utiliza por debajo la permutación Keccak), SHAKE (función de salida extensible hash que utiliza por debajo la permutación Keccak, también llamada XOF), o ASCON (algoritmo de cifrado) utilizan por debajo las funciones esponja

> 🗒️ **Notas:** 73

## Diapositiva 74

**Funciones resumen**
**74**
**74**
**74**
**74**
**74**
**74**
**Construcciones: función esponja**

> 🗒️ **Notas:** 74

## Diapositiva 75

**Funciones resumen**
**75**
**75**
**75**
**75**
**75**
**75**
**Construcciones: función esponja**
- Se hace un XOR bit a bit del primer bloque de mensaje  con una constante inicial  (La cuál al igual que en M-D es un nothing up my sleeve number). A diferencia de M-D, los bloques en los que se dividen el mensaje, son más pequeños que el tamaño del estado interno.
- La permutación  transforma el estado interno en otro valor del mismo tamaño.
- Se vuelve a realizar un XOR bit a bit de parte del estado interno con el siguiente bloque de  , y se vuelve a aplicar la permutación . Este paso se repite hasta que se consumen todos los bloques del mensaje. Esto se considera la “fase de absorción”.
- Después de inyectar todos los mensajes, se aplica  una vez más a el estado interno y se saca un bloque de bits de estado para formar el hash. Si se necesita un hash más largo, se vuelve a aplicar  , y se extrae otro bloque de bits, así hasta que el hash tenga la longitud deseada. Esto se considera la “fase de escurrir”

> 🗒️ **Notas:** 75

## Diapositiva 76

**Funciones resumen**
**76**
**76**
**76**
**76**
**76**
**76**
**Construcciones: función esponja**
- La seguridad de la función esponja depende del tamaño de su estado interno y el tamaño de bloque utilizado para dividir el mensaje en  bloques de  bits. Si el tamaño de bloque es de  bits, y el tamaño del estado interno es de bits, entonces hay  bits del estado interno que no deben de ser mezclados con el siguiente mensaje, y deben de pasar tal cual a la siguiente permutación.
- El valor  es la capacidad de la función esponja, y establece el nivel de seguridad de la función esponja en . Por ejemplo, para alcanzar una seguridad de 256 bits con un  de 64 bits, el estado interno debería de tener por lo menos  bits. Al igual que el M-D, el nivel de seguridad también depende de la longitud del hash de salida. Por ello el nivel de seguridad de la función esponja contra ataques de colisiones es el valor más pequeño entre  y .
- La permutación  debe de comportarse como una permutación aleatoria sin sesgo estadístico. El padding también es necesario en caso de que el último bloque de mensaje sea menor que .

> 🗒️ **Notas:** 76

## Diapositiva 77

**Ejercicios**
**77**
**77**
**77**
**77**
**77**
**77**
- ¿Por qué las funciones esponja no mezclan el bloque de mensaje con todo el estado interno, sino solo con los primeros bits?
- Queremos diseñar una función esponja con seguridad de 128 bits frente a colisiones y usamos bloques de mensaje de bits. ¿Cuál debe ser como mínimo la capacidad ?¿Cuál será entonces el tamaño mínimo del estado interno ?
- ¿Qué parámetros debería tener una función esponja con una resistencia a colisiones de 256 bits y un tamaño de bloque  de 1024 bits?

> 🗒️ **Notas:** 77

## Diapositiva 78

**Ejercicios**
**78**
**78**
**78**
**78**
**78**
**78**
- Un proveedor de servicios de almacenamiento ofrece a sus clientes la siguiente prueba de almacenamiento para que los clientes puedan comprobar que el servidor continúa almacenando un mensaje dado por el cliente:
- El cliente manda al proveedor un desafío .
- El proveedor calcula el hash con SHA-256 tal que , y envía  al cliente.
- El cliente calcula , y compara si  para comprobar si el proveedor no ha borrado el mensaje almacenado.
- Explica porque el proveedor está estafando al cliente. ¿Hubiera sido posible la estafa si se hubiera usado SHA-3? ¿Con solo SHA-256 como modificarías el protocolo para evitar la estafa al cliente?

> 🗒️ **Notas:** 78

