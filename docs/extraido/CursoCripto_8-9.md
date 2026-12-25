# CursoCripto_8-9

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

**08 Message Authentication Codes (MACs)**
**2**

## Diapositiva 3

**Message Authentication Codes**
**3**
**3**
**3**
**3**
**3**
**3**
- Un algoritmo MAC  es un par de algoritmos eficientes, y  , dónde  es el algoritmo de firma, y  es el algoritmo de verificación. El algoritmo  genera una etiqueta o tag, el algoritmo  la verifica. Este algoritmo siempre debe de cumplir que:
- Diremos que un algoritmo MAC tiene un espacio de clave finito  , los mensajes tienen un espacio normalmente infinito , y los tags tienen un espacio finito .
**¿Qué es un MAC?**

> 🗒️ **Notas:** 3

## Diapositiva 4

**Message Authentication Codes**
**4**
**4**
**4**
**4**
**4**
**4**
**¿Qué es un MAC?**
- Es trivial ver que, si el algoritmo MAC es seguro, un adversario “ppt eficiente” no podrá falsificar un tag válido para un mensaje que no haya sido firmado y enviado, si no posee la clave de firma k.
- Sabiendo esto, podríamos afirmar que un MAC es seguro si un adversario que puede leer y modificar las comunicaciones, aun así, no es capaz de crear un tag válido para un mensaje no firmado previamente m’. Sin embargo, esto no refleja con precisiones el modelo de ataque que suelen tener los adversarios en la vida real, dónde es común que un adversario pueda conseguir firmas de mensajes a su elección. Es por ello que vamos a definir una nueva noción de seguridad: EUF-CMA.

> 🗒️ **Notas:** 4

## Diapositiva 5

**Message Authentication Codes**
**5**
**5**
**5**
**5**
**5**
**5**
**Noción de seguridad EUF-CMA**
- En el modelo EUF-CMA (Existential Unforgeability under Choosen Message Attack), permitimos que el adversario solicite etiquetas para mensajes arbitrarios  a su elección. Este ataque, permite al adversario recopilar enormes cantidades de pares válidos de mensajes y etiquetas. Es evidente que estamos otorgando al adversario un poder considerable, resulta difícil imaginar que un usuario sea tan imprudente como para firmar mensajes arbitrarios proporcionados por un atacante. No obstante, veremos que los ataques de mensaje elegido se dan en situaciones reales. Nos referimos a los pares mensaje-etiqueta  que el adversario obtiene mediante el ataque de mensaje elegido como pares firmados.
- Utilizando el ataque de mensaje elegido, pedimos al atacante que cree una falsificación existencial de MAC. Es decir, el atacante solo tiene que crear un nuevo par válido de mensaje y etiqueta . Por “nuevo” entendemos un par mensaje-etiqueta que sea diferente de todos los pares firmados. El atacante es libre de elegir  arbitrariamente; de hecho,  no tiene por qué tener ningún formato o significado especial y puede ser un revoltijo de bits.

> 🗒️ **Notas:** 5

## Diapositiva 6

**Message Authentication Codes**
**6**
**6**
**6**
**6**
**6**
**6**
**Noción de seguridad EUF-CMA**
- Decimos que un sistema MAC es seguro si ni siquiera un adversario capaz de lanzar un ataque de mensaje elegido puede crear una falsificación existencial. No obstante, como veremos, esta definición conservadora resulta muy natural y nos permite utilizar los MAC para muchas aplicaciones diferentes. Vamos a formalizar esta definición:
- Un MAC  , definido matemáticamente sobre    es EUF-CMA seguro sí para “ppt eff”:
- El retador escoge una clave uniformemente al azar
- El adversario  pide al retador los tags de mensaje elegidos, los cuales pertenecen al conjunto de mensajes firmados
- El retador calcula los tags de todos los mensajes pedidos por el adversario, y le devuelve a este el resultado
- El adversario genera un par  y se lo manda al retador.
- El adversario gana el juego si el retador verifica  , y la probabilidad de que esta tupla se verifique tiene una probabilidad no despreciable tal que:

> 🗒️ **Notas:** 6

## Diapositiva 7

**Message Authentication Codes**
**7**
**7**
**7**
**7**
**7**
**7**
**Noción de seguridad EUF-CMA**
**La ventaja del adversario contra el retador vendría definida por:**
- Si está ventaja es despreciable, podemos afirmar que este es un algoritmo de MAC seguro.

> 🗒️ **Notas:** 7

## Diapositiva 8

**Message Authentication Codes**
**8**
**8**
**8**
**8**
**8**
**8**
**Ataques de Replay**
- Los MAC no son inmunes a los ataques que implican la repetición de identificadores. Por ejemplo, si alguien interceptara las comunicaciones entre dos nodos, podría captura mensajes y posteriormente reenviarlos, de tal manera que, al estar ya firmados, el receptor los daría siempre por válidos. Para evitar este tipo de ataques de repetición, los protocolos incluyen un número de mensaje en cada mensaje. Este número se incrementa con cada nuevo mensaje y el MAC lo autentica junto con el mensaje. El destinatario recibe los mensajes numerados 1, 2, 3, 4, y así sucesivamente.
- Así, si un atacante intenta enviar de nuevo el mensaje 1, el destinatario se da cuenta de que este mensaje está fuera de orden y de que se trata de una posible repetición del mensaje 1 anterior.

> 🗒️ **Notas:** 8

## Diapositiva 9

**Message Authentication Codes**
**9**
**9**
**9**
**9**
**9**
**9**
**MACs a partir de PRFs**
- Previamente utilizamos PRFs para construir sistemas de cifrado como DES o AES. Una PRF tiene requisitos de seguridad más fuertes que un MAC. Mientras que como hemos mostrado previamente, un algoritmo de MAC es seguro si un adversario no puede generar un tag válido para un mensaje no firmado previamente, o lo que es lo mismo, no puede predecir la salida del algoritmo de MAC para un mensaje  sin saber el valor de la clave usada .
- Por otro lado, una PRF es segura si un adversario no puede distinguir sus salidas de strings completamente aleatorios sin el valor de la clave .
- Esto significa que cualquier PRF segura con un tamaño de salida  los bastante grande (en la práctica mayor a ), es también un MAC seguro.
- Pregunta: Dada una PRF segura:  , ¿es la siguiente función una PRF segura? ¿Y un MAC seguro?:

> 🗒️ **Notas:** 9

## Diapositiva 10

**Ejercicios**
**10**
**10**
**10**
**10**
**10**
**10**
- Dados los siguientes algoritmos MAC definidos como   dónde su clave  es elegida uniformemente al azar de un espacio lo suficientemente grande como para ser considerado seguro. Decir si son seguros según la noción de seguridad EUF-CMA:
- 1.   (siendo  la longitud del tag)
- 2.
- 3.
- 4. Sea una PRF segura:
- ( significa los últimos 32 bits de la salida)
- 5. Sea una PRF segura, y siendo cada mensaje :

> 🗒️ **Notas:** 10

## Diapositiva 11

**Message Authentication Codes**
**11**
**11**
**11**
**11**
**11**
**11**
**MACs a partir de funciones hash**
- La mayoría de los algoritmos MAC utilizado en la criptografía actual, están construidos sobre primitivas ya existentes, estas son predominantemente funciones de hash con algunos casos en los que se utilizan cifrados de bloque, en esta sección nos enfocaremos en los algoritmos MAC basados en funciones de hash.
- ¿Cómo creamos un MAC a partir de un hash?

> 🗒️ **Notas:** 11

## Diapositiva 12

**Message Authentication Codes**
**12**
**12**
**12**
**12**
**12**
**12**
**MACs a partir de funciones hash: Secret Prefix construction**
- La opción más obvia sería simplemente llamar a la función de hash concatenando en el input de esta la clave y el mensaje, tal que:
- , esta técnica se llama Secret-Prefix construction, y es totalmente insegura para funciones de hash vulnerables a ataques de extensión de longitud (todos los hashes basados en la construcción Merkle-Damgård son vulnerables a este tipo de ataques,).
- Un atacante que conozca un   y su tag, puede calcular sin conocer la clave  usada, un tag para un mensaje extendido:

> 🗒️ **Notas:** 12

## Diapositiva 13

**Message Authentication Codes**
**13**
**13**
**13**
**13**
**13**
**13**
**MACs a partir de funciones hash: Secret Prefix construction**
- Esto es posible porque el valor  revela el estado interno del hash, un atacante puede usarlo como estado inicial y continuar procesando x, solo necesita estimar la longitud en bits de  para poder calcular correctamente el padding.
- Adicionalmente, si el algoritmo MAC permite claves de distintas longitudes, también se puede atacar la construcción fácilmente. Por ejemplo, estas tuplas de clave-mensaje darán el mismo tag:
- ,
- La conclusión es que generalmente esta construcción por si sola, no sirve para crear un MAC seguro a partir de un hash seguro.

> 🗒️ **Notas:** 13

## Diapositiva 14

**Message Authentication Codes**
**14**
**14**
**14**
**14**
**14**
**14**
**MACs a partir de funciones hash: Secret Suffix construction**
- Si simplemente hacemos , aumentaremos la seguridad enormemente respecto de la Secret-Prefix construction, el MAC resultante ya no será inseguro incluso si el hash subyacente es vulnerable ataques de extensión de longitud.
- Existe un ataque que rompe la seguridad EUF-CMA de la construcción Secret-Suffix si la función de hash subyacente no tiene una buena resistencia a colisiones. Este ataque funciona tal que:
- El adversario encuentra una colisión para dos mensajes  y
- El adversario consulta el oráculo el tag de  y obtiene
- El adversario manda el desafío a el retador  para que este lo verifique, el retador siempre lo dará por correcto, creando una falsificación exitosamente.
- En la práctica, siempre que se usa esta construcción, se usa con una función de hash resistente a colisiones.

> 🗒️ **Notas:** 14

## Diapositiva 15

**Message Authentication Codes**
**15**
**15**
**15**
**15**
**15**
**15**
**MACs a partir de funciones hash: HMAC**
- La construcción HMAC (Hash-based Message Authentication Code) te permite crear un MAC seguro a partir de una función de hash siempre que la función hash interna sea resistente a colisiones, pero incluso si ese no es el caso, aun así, sigue siendo segura si la función hash utiliza internamente una función de compresión que actúe como una PRF.
- HMAC calcula un tag a partir de una función de hash  tal que:
- Tanto la clave  como el tag  son de tamaño variable, la clave puede tener tamaño de cero a infinito, y el tag puede tener de 0 a el tamaño de salida de la función hash subyacente. La seguridad de la construcción en bits será el valor menor de entre la longitud de la clave en bits, y la longitud del tag en bits.

> 🗒️ **Notas:** 15

## Diapositiva 16

**Message Authentication Codes**
**16**
**16**
**16**
**16**
**16**
**16**
**MACs a partir de funciones hash: HMAC**
- Tanto la clave  como el tag  son de tamaño variable, la clave puede tener tamaño de cero a infinito, y el tag puede tener de 0 a el tamaño de salida de la función hash subyacente. La seguridad de la construcción en bits será el valor menor de entre la longitud de la clave en bits, y la longitud del tag en bits.
- ipad es el string hexadecimal 3636363, y opad es el string hexadecimal 5c5c5c….5c, ambos tienes la misma longitud que el tamaño de bloque interno de la función de hash utilizada. HMAC siempre va acompañado del nombre de la función hash subyacente, por ejemplo: HMAC-SHA256, HMAC-SHA512, etc.
- Ha día de hoy HMAC con SHA-256/512 es el algoritmo MAC más utilizado, está estandarizado en muchos estándares criptográficos, no se conoce ningún ataque eficiente contra la construcción (con una longitud de clave y de tag con un nivel de seguridad adecuado), es fácil de implementar de forma segura, es resistente de forma nativa a ataques de side-channel y es muy rápido en la mayoría de los procesadores modernos.
- La longitud de clave empleada hoy en día en la mayoría de los protocolos que usan HMAC es de 256 bits, lo cual es suficiente como para ser seguro incluso contra un adversario cuántico. El tag debe ser del máximo tamaño posible, siendo el mínimo recomendable de 128 bits.
- HMAC-SHA256/512 también cumple las nociones de seguridad de una PRF si se parametriza adecuadamente, y puede utilizarse como PRF cuándo sea necesario.

> 🗒️ **Notas:** 16

## Diapositiva 17

**Message Authentication Codes**
**17**
**17**
**17**
**17**
**17**
**17**
**MACs a partir de PRPs: CBC-MAC y CMAC**
- Como hemos visto en el capítulo anterior, muchas funciones de hash utilizan una PRP de tamaño de entrada y salida  lo suficientemente grande, aprovechando la propiedad de que una PRP no tiene colisiones de salida, para construir una función de compresión gracias a la construcción de Davies-Meyer. En otras palabras, es una PRP dentro de una función de compresión, dentro de la construcción de Merkle–Damgård, dentro de la construcción de HMAC, por lo que: ¿Por qué no utilizar una PRP para construir directamente un MAC?

> 🗒️ **Notas:** 17

## Diapositiva 18

**Message Authentication Codes**
**18**
**18**
**18**
**18**
**18**
**18**
**MACs a partir de PRPs: CBC-MAC**
- CBC-MAC es muy simple, para calcular un tag  de un mensaje  , simplemente utilizamos una PRP segura en modo CBC con un IV inicial a todo cero, y descartamos todos los bloques de texto cifrado excepto el último, tal que:

> 🗒️ **Notas:** 18

## Diapositiva 19

**Message Authentication Codes**
**19**
**19**
**19**
**19**
**19**
**19**
**MACs a partir de PRPs: CBC-MAC**
- CBC-MAC es increíblemente fácil de atacar en el modelo EUF-CMA en el caso de que autentique mensajes de longitud variable. El ataque a CBC-MAC para mensajes de longitud variable funciona así:
- El adversario pide al oráculo los tags  de dos mensajes arbitrarios .
- El adversario calcula un tercer mensaje
- El adversario manda a verificar la tupla , la cual será verificada por el retador el 100% de las veces, por lo que
- Como podemos ver, es trivial para un adversario falsificar un tag para un mensaje que no ha sido enviado previamente al oráculo EUF-CMA.
- Este ataque funciona porque cuando el retador calcula el tag de , primero calcula  , y luego calcula . Por lo que siempre un adversario puede crear una tupla válida  para un mensaje no procesado previamente, dadas dos tuplas de .

> 🗒️ **Notas:** 19

## Diapositiva 20

**Message Authentication Codes**
**20**
**20**
**20**
**20**
**20**
**20**
**MACs a partir de PRPs: CMAC**
- CMAC arregla el problema de CBC-MAC, para ello procesa el último bloque con una clave diferente a los bloques previos, para ello, a partir de  , se derivan  . Todos los bloques se utilizan usando  menos el último que previamente ha hacer , se inserta  o  según si se necesita padding o no, mediante un XOR bit a bit.

> 🗒️ **Notas:** 20

## Diapositiva 21

**Message Authentication Codes**
**21**
**21**
**21**
**21**
**21**
**21**
**MACs a partir de PRPs: CMAC**
- CMAC cuando la longitud del mensaje es múltiplo de el tamaño de bloque de la PRP:
- CMAC cuando la longitud del mensaje NO es múltiplo del tamaño de bloque de la PRP:

> 🗒️ **Notas:** 21

## Diapositiva 22

**Message Authentication Codes**
**22**
**22**
**22**
**22**
**22**
**22**
**MACs a partir de PRPs: CMAC**
- A diferencia del modo CBC de cifra, CMAC no toma un IV como parámetro, y es totalmente determinista, lo cual esta bien para un algoritmo de MAC, y nos quita el peso de la gestión de un IV.
- CMAC en la práctica, casi siempre se usa con AES. Aunque teóricamente se puede usar con cualquier cifrado de bloque haciendo los ajustes precisos.

> 🗒️ **Notas:** 22

## Diapositiva 23

**Message Authentication Codes**
**23**
**23**
**23**
**23**
**23**
**23**
**MACs especializados: KMAC**
- KMAC, o Keccak Message Authentication Code, es una construcción MAC basada en Keccak, la misma función esponja utilizada por SHA-3. En lugar de aplicar una construcción externa como HMAC sobre una función de hash, KMAC introduce directamente la clave, el mensaje y una cadena opcional de personalización dentro de una instancia de cSHAKE. Existen dos variantes principales, KMAC128 y KMAC256, que ofrecen aproximadamente 128 y 256 bits de seguridad respectivamente.
- Una diferencia importante respecto de HMAC es que KMAC puede producir tags de longitud arbitraria, ya que está construido sobre una función de salida extensible. También proporciona separación de dominios y permite incluir una cadena de personalización para distinguir diferentes protocolos o usos de una misma clave. KMAC no requiere utilizar HMAC-SHA3, y generalmente debe preferirse cuando se quiere construir un MAC utilizando la familia SHA-3, ya que aprovecha directamente las propiedades de la construcción esponja.

> 🗒️ **Notas:** 23

## Diapositiva 24

**Message Authentication Codes**
**24**
**24**
**24**
**24**
**24**
**24**
**MACs especializados: Poly-1305**
- Poly1305 es un MAC diseñado para ofrecer un rendimiento muy alto mediante operaciones aritméticas sobre el número primo . El mensaje se divide en bloques, estos bloques se interpretan como números y se procesan mediante la evaluación de un polinomio cuya variable forma parte de la clave secreta. El resultado final se reduce módulo y se combina con una segunda parte de la clave para producir un tag de 128 bits.
- La clave empleada directamente por Poly1305 debe ser de un solo uso. Si se utiliza la misma clave para autenticar varios mensajes, un adversario puede obtener relaciones algebraicas entre los tags y llegar a construir falsificaciones. Por este motivo, Poly1305 normalmente se combina con un cifrado como ChaCha20, que deriva una clave diferente para cada nonce. Esta combinación da lugar a ChaCha20-Poly1305, una construcción AEAD muy rápida y ampliamente utilizada en TLS 1.3. En este contexto, reutilizar un nonce con la misma clave principal rompe las garantías de seguridad tanto del cifrado como del MAC.

> 🗒️ **Notas:** 24

## Diapositiva 25

**Message Authentication Codes**
**25**
**25**
**25**
**25**
**25**
**25**
**MACs especializados: SipHash**
- SipHash es una familia de PRFs que también puede utilizarse como MAC y está específicamente optimizada para autenticar mensajes cortos. Su diseño utiliza operaciones sencillas sobre palabras de 64 bits, principalmente sumas, rotaciones y operaciones XOR (red ARX). La variante más conocida es SipHash-2-4, que aplica dos rondas de procesamiento por cada bloque del mensaje y cuatro rondas adicionales antes de producir el resultado.
- SipHash se utiliza principalmente para proteger tablas hash frente a ataques de denegación de servicio basados en colisiones escogidas por el adversario. No suele ser la opción adecuada para autenticar grandes volúmenes de datos, donde Poly1305, KMAC o HMAC pueden resultar más convenientes. Además, la versión más habitual genera un tag de 64 bits, una longitud demasiado pequeña para muchos protocolos criptográficos generales cuando se permite un gran número de intentos de verificación. Por lo tanto, SipHash es especialmente útil como función hash con clave para entradas pequeñas, pero no debe considerarse un sustituto universal de HMAC, CMAC o Poly1305.

> 🗒️ **Notas:** 25

## Diapositiva 26

**Message Authentication Codes**
**26**
**26**
**26**
**26**
**26**
**26**
**MACs especializados: GMAC**
- GMAC es un algoritmo MAC construido a partir de un cifrado de bloque, normalmente AES, y corresponde a la función de autenticación del modo GCM cuando no se cifra ningún mensaje. Para calcular el tag, GMAC combina una clave secreta con un nonce único y procesa los datos mediante una función de hashing universal llamada GHASH, que permite trabajar con los bloques en paralelo.
- A diferencia de HMAC y CMAC, GMAC no es determinista, ya que requiere un nonce que nunca debe repetirse con una misma clave: reutilizarlo puede revelar información sobre la clave interna de autenticación y permitir la falsificación de tags. GMAC ofrece un rendimiento muy elevado, especialmente en procesadores con aceleración para AES y operaciones en campos binarios, pero su seguridad depende estrictamente de una correcta gestión de los nonces.

> 🗒️ **Notas:** 26

## Diapositiva 27

**09 Cifrado Autenticado**
**27**

## Diapositiva 28

**Cifrado Autenticado**
**28**
**28**
**28**
**28**
**28**
**28**
- Hasta ahora hemos estudiado cómo los cifrados de flujo y los cifrados de bloque permiten proporcionar confidencialidad a la información. También hemos visto cómo los algoritmos de tipo MAC (Message Authentication Code) permiten garantizar la autenticidad y la integridad de un mensaje.
- En este capítulo aprenderemos a construir cifrados autenticados (authenticated encryption), mecanismos criptográficos que combinan ambas propiedades y proporcionan simultáneamente confidencialidad, integridad y autenticidad sobre los datos protegidos. Analizaremos los distintos enfoques para combinar cifrado y autenticación, así como las ventajas de emplear esquemas diseñados específicamente para este propósito.
- Finalmente, veremos cómo los cifrados autenticados permiten alcanzar nociones de seguridad más fuertes, en particular la seguridad frente a ataques de texto cifrado elegido (IND-CCA), una de las propiedades más importantes de los sistemas criptográficos modernos.

> 🗒️ **Notas:** 28

## Diapositiva 29

**Cifrado Autenticado**
**29**
**29**
**29**
**29**
**29**
**29**
- Un cifrado ε, definido matemáticamente sobre    es IND-CCA seguro sí para “eff” :
- En  el retador cifra el primero de los dos mensajes de la CCA query.
- En  el retador cifra el segundo de los dos mensajes de la CCA query.
- El adversario devuelve  (“estas cifrando el primero de los mensajes) o  (“estas cifrando el segundo de los mensajes)
- El cifrado es IND-CCA seguro si:
- es “insignificante”.

> 🗒️ **Notas:** 29

## Diapositiva 30

**Cifrado Autenticado**
**30**
**30**
**30**
**30**
**30**
**30**
**Combinando un MAC y un cifrado**
**Sea   un cifrado IND-CPA seguro, y  un algoritmo MAC**
- EUF-CMA seguro, podemos construir automáticamente un cifrado autenticado IND-CCA seguro.
- La clave usada para el cifrado y para el MAC deben de ser dos claves independientes (normalmente las dos claves se derivan de una misma clave con una función de derivación de claves en la práctica). Si el MAC devuelve un error de integridad, no se devolverá el texto claro.
- Para ello hay varias opciones:

> 🗒️ **Notas:** 30

## Diapositiva 31

**Cifrado Autenticado**
**31**
**31**
**31**
**31**
**31**
**31**
**Combinando un MAC y un cifrado: Encrypt and MAC**

> 🗒️ **Notas:** 31

## Diapositiva 32

**Cifrado Autenticado**
**32**
**32**
**32**
**32**
**32**
**32**
**Combinando un MAC y un cifrado: MAC then Encrypt**

> 🗒️ **Notas:** 32

## Diapositiva 33

**Cifrado Autenticado**
**33**
**33**
**33**
**33**
**33**
**33**
**Combinando un MAC y un cifrado: Encrypt then MAC**

> 🗒️ **Notas:** 33

## Diapositiva 34

**Ejercicios**
**34**
**34**
**34**
**34**
**34**
**34**
- Ejercicio: Analiza las propiedades de cada una de las tres combinaciones de cifrado y MAC vistas previamente, ¿Cuál crees que es la más segura?

> 🗒️ **Notas:** 34

## Diapositiva 35

**Cifrado Autenticado**
**35**
**35**
**35**
**35**
**35**
**35**
**Cifrado Autenticado: definición**
- Un cifrado autenticado proporciona simultáneamente confidencialidad, integridad y autenticidad mediante una única construcción. El algoritmo devuelve un texto cifrado junto con un tag que permite detectar modificaciones. Además, suele ofrecer mayor eficiencia y reduce los errores de diseño asociados a la combinación manual de un cifrado y un MAC.
- Un cifrado autenticado , está definido matemáticamente sobre   siendo  todo el conjunto de claves posibles,  todo el conjunto de plaintexts posibles (texto en claro),  todo el conjunto de ciphertexts posibles (textos cifrados),  el conjunto de vectores de inicialización posibles, y  el conjunto de tags de autenticación posibles.

> 🗒️ **Notas:** 35

## Diapositiva 36

**Cifrado Autenticado**
**36**
**36**
**36**
**36**
**36**
**36**
**Cifrado Autenticado: definición**
- Desde el punto de vista de la seguridad, un esquema de cifrado autenticado ofrece mayores garantías que un cifrado convencional, ya que proporciona simultáneamente confidencialidad, integridad y autenticidad. Durante el descifrado, el texto plano solo debe entregarse o procesarse si la etiqueta de autenticación es válida. Si la verificación falla, el ciphertext se rechaza sin revelar su contenido.
- Esta propiedad impide que un atacante modifique textos cifrados y obtenga información útil sobre los mensajes resultantes mediante consultas de descifrado. Por tanto, un esquema de cifrado autenticado correctamente diseñado e implementado puede proporcionar seguridad frente a ataques de texto cifrado elegido, es decir, seguridad IND-CCA. No obstante, esta garantía depende de que se cumplan las condiciones particulares del esquema, como la correcta gestión de los nonces, la autenticación de todos los datos relevantes y la ausencia de filtraciones a través de mensajes de error o canales laterales.

> 🗒️ **Notas:** 36

## Diapositiva 37

**Cifrado Autenticado**
**37**
**37**
**37**
**37**
**37**
**37**
**Cifrado Autenticado: AEAD**
- En muchos casos de uso reales, no es necesario cifrar todos los elementos de un mensaje. Por ejemplo, puede ser necesario cifrar y autenticar el payload, ya que contiene la información sensible, pero mantener visibles ciertas cabeceras de red que proporcionan los datos necesarios para enrutar el paquete hasta su destino. Aunque estas cabeceras no se cifren, sí deben autenticarse para impedir que un atacante pueda modificarlas sin que el receptor lo detecte.
- Para cubrir esta necesidad se utilizan los esquemas AEAD (Authenticated Encryption with Associated Data). Estos permiten cifrar y autenticar una parte del mensaje, mientras que los datos asociados permanecen en claro, pero también quedan protegidos frente a modificaciones. De esta forma, el receptor puede comprobar la integridad y autenticidad tanto del contenido cifrado como de la información adicional no confidencial.

> 🗒️ **Notas:** 37

## Diapositiva 38

**Cifrado Autenticado**
**38**
**38**
**38**
**38**
**38**
**38**
**Cifrado Autenticado: AEAD**
- A diferencia de un cifrado autenticado simple, se definen sobre  dónde  es el espacio referente a los datos asociados, dónde:
- (Se que la cosa se ha puesto bastante liosa, pero os prometo que de aquí no se complica mucho más en criptografía simétrica).

> 🗒️ **Notas:** 38

## Diapositiva 39

**Cifrado Autenticado**
**39**
**39**
**39**
**39**
**39**
**39**
**Cifrado Autenticado: AEAD**
- Si una persona que no posee la clave modifica el texto cifrado o los datos asociados, la operación de autenticación fallará. Asimismo, no es posible descifrar y autenticar el texto cifrado sin disponer de los datos asociados, ni autenticar estos últimos sin el texto cifrado. Esto significa que el cifrado AEAD vincula criptográficamente la integridad de la tupla formada por el texto cifrado y los datos asociados.
- Además, los esquemas AEAD son muy flexibles. Si se introducen datos asociados vacíos, el esquema se comporta como un cifrado autenticado convencional (AE), ya que cifra y autentica únicamente el texto en claro. Por el contrario, si se introduce un texto en claro vacío, el esquema se comporta como un código de autenticación de mensajes (MAC), autenticando únicamente los datos asociados.
- Debido a la seguridad IND-CCA que brindan los AEAD, y la flexibilidad para comportarse como un AE, un MAC, o un AEAD según lo necesitado y la capacidad de autenticar conjuntamente datos asociados y textos planos, los cifrados AEAD hoy en día son el estándar para los cifrados autenticados.

> 🗒️ **Notas:** 39

## Diapositiva 40

**Ejercicios**
**40**
**40**
**40**
**40**
**40**
**40**
- Ejercicio1: Sea  un cifrado autenticado IND-CCA seguro, demuestra si los siguientes cifrados derivados son IND-CCA:
- Ejercicio2: Sea  un cifrado de bloque en modo CTR IND-CPA seguro, y  una función de hash resistente a colisiones, ¿Es el siguiente cifrado IND-CCA seguro?
- ¿Hubiera sido seguro el esquema si hubiéramos usado CBC en vez de CTR?

> 🗒️ **Notas:** 40

## Diapositiva 41

**Cifrado Autenticado**
**41**
**41**
**41**
**41**
**41**
**41**
**GCM**
- GCM, o Galois/Counter Mode, es uno de los modos de cifrado autenticado más extendidos. Proporciona confidencialidad mediante un cifrado de bloques en modo CTR y garantiza la integridad y autenticidad de los datos mediante GHASH, una función de hash universal basada en multiplicaciones en el campo finito . Aunque GCM puede emplearse con cualquier cifrado de bloques cuyo tamaño de bloque sea de 128 bits, su combinación habitual y estandarizada en el SP 800-38D es AES-GCM con IVs de 12 bytes.

> 🗒️ **Notas:** 41

## Diapositiva 42

**Cifrado Autenticado**
**42**
**42**
**42**
**42**
**42**
**42**
**GCM**

> 🗒️ **Notas:** 42

## Diapositiva 43

**Cifrado Autenticado**
**43**
**43**
**43**
**43**
**43**
**43**
**GCM**
- Este diagrama representa el funcionamiento de GCM aplicado a dos bloques de datos asociados de 128 bits y a tres bloques de texto en claro, también de 128 bits. La subclave de autenticación  se deriva de la clave de cifrado original mediante el cifrado de un bloque de 128 bits compuesto íntegramente por ceros. A continuación, los bloques de datos asociados y los bloques de texto cifrado se procesan mediante GHASH, combinándolos sucesivamente con operaciones XOR y multiplicaciones en el campo finito . Al final se incorpora un bloque adicional de 128 bits que contiene, codificadas como enteros de 64 bits en formato big-endian, las longitudes en bits de los datos asociados y del texto cifrado. Como GHASH es una función lineal, lo que contribuye a su elevada eficiencia, su resultado se protege mediante una máscara secreta obtenida al cifrar el bloque contador inicial ​. Finalmente, ambos valores se combinan mediante una operación XOR para producir la etiqueta de autenticación, que puede tener una longitud de hasta 128 bits.
- GHASH tiene un problema, y es que es subóptimo ya que se tarda más en hacer una operación de GHASH que una de AES, por lo que acaba siendo cuello de botella respecto de la velocidad del algoritmo. Además, al estar basado en CTR, hereda las mismas vulnerabilidades de este.

> 🗒️ **Notas:** 43

## Diapositiva 44

**Ejercicios**
**44**
**44**
**44**
**44**
**44**
**44**
**¿Es GCM paralelizable?**
- ¿Es GCM con IV implementado como contador IND-CCA?
- ¿Es GCM con IV aleatorio NM-CPA?
- ¿Es GCM con IV constante OW-COA?
- ¿Qué pasaría sí devolviéramos el tag sin hacer el XOR con la máscara del final?
- ¿Es GMAC con IV constante EUF-CMA?
- ¿Qué pasaría si no metiéramos la longitud de los datos asociados y de los datos cifrados en el GHASH?
- ¿Cada cuantos mensajes cifrados hay que cambiar la clave si gestionamos el IV como un valor aleatorio? ¿Y cómo un contador?
- ¿Qué pasaría si por casualidad ? ¿Y si ?

> 🗒️ **Notas:** 44

## Diapositiva 45

**Cifrado Autenticado**
**45**
**45**
**45**
**45**
**45**
**45**
**CCM**
- CCM (Counter with CBC-MAC) es un modo de operación de tipo AEAD que proporciona simultáneamente confidencialidad, integridad y autenticidad de los datos. Para ello combina el modo CTR (Counter Mode), encargado del cifrado del plaintext, con CBC-MAC (Cipher Block Chaining Message Authentication Code), utilizado para autenticar tanto el mensaje como los datos asociados (AAD). CCM requiere que el algoritmo de cifrado de bloque subyacente disponga de un tamaño de bloque de al menos 128 bits. En la práctica, casi siempre se implementa utilizando AES, dando lugar al ampliamente utilizado AES-CCM. Este modo fue estandarizado por el NIST en la especificación SP 800-38C y se utiliza en numerosos protocolos de comunicaciones y dispositivos embebidos. Funciona de la siguiente manera:

> 🗒️ **Notas:** 45

## Diapositiva 46

**Cifrado Autenticado**
**46**
**46**
**46**
**46**
**46**
**46**
**CCM**

> 🗒️ **Notas:** 46

## Diapositiva 47

**Cifrado Autenticado**
**47**
**47**
**47**
**47**
**47**
**47**
**CCM**
- El valor  es una flag de 1 byte utilizada para indicar que tamaño tiene el IV y que tamaño tiene el contador, ya que en CCM el IV puede ser de tamaño variable entre 7 y 13 bytes. El Bloque  sirve como punto de entrada al CBC-MAC. Su función es indicar todos los parámetros relevantes de la operación para que queden autenticados, este bloque es muy importante porque arregla ciertas vulnerabilidades de CBC-MAC al autenticar también el IV utilizado, la longitud real del mensaje, la presencia de AAD, el tamaño del tag, etc. Su disposición es la siguiente:
- Dónde Flags codifica datos como si hay datos asociados, el tamaño del nonce, del tag, etc. Nonce es el IV elegido, y L es la longitud del texto plano en bytes codificada en big-endian, nótese que cuánto mayor es el IV, menor es el tamaño en bytes del campo para codificar la longitud en bytes.

> 🗒️ **Notas:** 47

## Diapositiva 48

**Cifrado Autenticado**
**48**
**48**
**48**
**48**
**48**
**48**
**CCM**
- AES-CCM es especialmente popular en entornos con recursos limitados, como dispositivos IoT y redes inalámbricas, donde destaca por su simplicidad de implementación al basarse únicamente en operaciones AES. Por este motivo ha sido adoptado en estándares como IEEE 802.11i (WPA2), Bluetooth Low Energy (BLE) y otros protocolos de comunicaciones seguras. CCM sigue siendo una opción muy utilizada cuando se prioriza la compatibilidad, la simplicidad de implementación o la disponibilidad de aceleración hardware para AES. Su principal ventaja es que utiliza exclusivamente primitivas criptográficas basadas en AES, evitando la necesidad de algoritmos adicionales para el cálculo de la autenticación.

> 🗒️ **Notas:** 48

## Diapositiva 49

**Ejercicios**
**49**
**49**
**49**
**49**
**49**
**49**
**¿Es CCM paralelizable?**
- ¿Qué tipo de combinación de cifrado y MAC es CCM?
- ¿Es CCM IND-CPA si se utiliza con un IV fijo? ¿Y OW-COA?
- Hemos instanciado CCM con AES-256 y IVs de 13 bytes de tamaño. ¿Cuál será la longitud máxima de mensaje en bytes que podemos cifrar de forma segura?
- Hemos instanciado CCM con AES-256 y IVs de 7 bytes de tamaño, los IVs los generaremos de forma uniformemente aleatoria. ¿Cuál es el número máximo de mensajes que podemos cifrar para una clave de forma segura? (Digamos que la probabilidad de colisión de IVs sea menor que )
- SI usamos solo la parte de datos asociados, y fijamos el IV a un valor fijo, ¿Es el MAC resultante es EUF-CMA?
- ¿Qué seguridad contra falsificación directa en bits ofrece CCM-AES256 con etiquetas de 16 bytes?

> 🗒️ **Notas:** 49

## Diapositiva 50

**Cifrado Autenticado**
**50**
**50**
**50**
**50**
**50**
**50**
**EAX**
- El modo EAX (Encrypt then authenticate then translate) es un modo AEAD que combina CTR para cifrar el mensaje con CMAC para autenticar el IV, los datos asociados y el texto cifrado. Cada elemento se autentica en un dominio diferente y las tres etiquetas resultantes se combinan mediante XOR para obtener la etiqueta final. El nonce debe ser único para cada operación realizada con una misma clave, al igual que en GCM y CCM. Puede utilizar cualquier cifrado de bloque para instanciarse mientras sea un cifrado de bloque seguro. Funciona de la siguiente manera:

> 🗒️ **Notas:** 50

## Diapositiva 51

**Cifrado Autenticado**
**51**
**51**
**51**
**51**
**51**
**51**
**EAX**

> 🗒️ **Notas:** 51

## Diapositiva 52

**Cifrado Autenticado**
**52**
**52**
**52**
**52**
**52**
**52**
**EAX**
- EAX permite el uso de IVs de longitud arbitraria, además si los datos asociados  se repiten para varios mensajes, puedes pre-calcular el tag de autenticación de los datos asociados , lo cual agiliza el proceso de cifrado y descifrado. Adicionalmente tiene todas las ventajas de CTR, y las de CMAC, un MAC que funciona como una PRF cuya seguridad está ampliamente probada.
- EAX no se usa tan ampliamente como CCM y GCM principalmente porque no fue adoptado como estándar NIST, tiene menos soporte en protocolos, bibliotecas y hardware, y normalmente no ofrece una ventaja decisiva de rendimiento: al igual que CCM, requiere dos tratamientos criptográficos por bloque, mientras que GCM permite mayor paralelización y alcanza velocidades superiores con la aceleración disponible en procesadores modernos. CCM, por su parte, ya está consolidado en numerosos estándares y dispositivos embebidos. Aunque EAX aporta ventajas técnicas, como procesamiento online, nonces de longitud flexible y un diseño basado únicamente en AES-CTR y CMAC, estas ventajas rara vez compensan la mayor interoperabilidad, certificación y optimización práctica de CCM y, especialmente, de GCM.

> 🗒️ **Notas:** 52

## Diapositiva 53

**Cifrado Autenticado**
**53**
**53**
**53**
**53**
**53**
**53**
**CHACHA20-POLY1305**
- ChaCha20-Poly1305, como indica su nombre, está compuesto por dos algoritmos diseñados por el matemático y criptógrafo Daniel J. Bernstein: ChaCha20, que proporciona el cifrado, y Poly1305, que proporciona la autenticación. Se trata de un esquema Encrypt-then-MAC, en el que primero se cifra el mensaje con ChaCha20 y posteriormente se calcula un código de autenticación (MAC) utilizando Poly1305. Una característica particular de Poly1305 es que requiere una clave distinta para cada MAC calculado, lo que se conoce como un one-time MAC. Para resolver este requisito, ChaCha20 se utiliza también para derivar una clave de un solo uso a partir de la clave secreta principal y del nonce empleado en la operación. Funciona tal que:

> 🗒️ **Notas:** 53

## Diapositiva 54

**Cifrado Autenticado**
**54**
**54**
**54**
**54**
**54**
**54**
**CHACHA20-POLY1305**

> 🗒️ **Notas:** 54

## Diapositiva 55

**Cifrado Autenticado**
**55**
**55**
**55**
**55**
**55**
**55**
**CHACHA20-POLY1305**
- Desde el punto de vista de la seguridad, ChaCha20-Poly1305 comparte una limitación importante con AES-GCM: la reutilización de un nonce (IV) con la misma clave tiene consecuencias catastróficas. Si se cifra más de un mensaje utilizando la misma combinación de clave y nonce, un atacante puede obtener información sobre los textos originales e incluso comprometer la autenticidad de las comunicaciones. Por ello, garantizar la unicidad del nonce es un requisito fundamental para la seguridad del esquema.
- La principal ventaja de ChaCha20-Poly1305 es su excelente rendimiento en software debido a la red ARX interna y su alta resistencia a ataques de canal lateral. Durante años ha sido considerado uno de los algoritmos AEAD más rápidos y eficientes en plataformas sin aceleración criptográfica específica, superando habitualmente a modos como AES-GCM o AES-CCM. Sin embargo, en los sistemas modernos que incorporan instrucciones hardware especializadas para AES y GCM (como AES-NI y PCLMULQDQ en procesadores x86), AES-GCM suele ofrecer un rendimiento superior, por lo que hoy en día ambos algoritmos conviven y su elección depende en gran medida de las características del hardware disponible.

> 🗒️ **Notas:** 55

## Diapositiva 56

**Cifrado Autenticado**
**56**
**56**
**56**
**56**
**56**
**56**
**Conclusión**
- Los cifrados AEAD representan, en buena medida, la máxima expresión de la criptografía simétrica moderna, ya que proporcionan seguridad IND-CCA y reúnen las principales propiedades que esperamos de un esquema de cifrado: confidencialidad, integridad y autenticidad. Podríamos seguir hablando de otros cifrados autenticados y de sus interesantes características, como OCB, uno de los diseños más rápidos; SIV, que mantiene importantes garantías de seguridad incluso cuando se utiliza incorrectamente el IV; KWP, empleado en módulos criptográficos para proteger claves; o ASCON, construido a partir de una función esponja y especialmente eficiente en dispositivos con pocos recursos. Como vemos, opciones no faltan, y cada una tiene su pequeño superpoder criptográfico.
- La criptografía simétrica es muy rápida, utiliza claves relativamente pequeñas y resulta ideal para cifrar grandes cantidades de información. Sin embargo, hay ciertos problemas que no resuelve con demasiada elegancia. El principal es la distribución de claves: antes de que dos personas puedan comunicarse de forma segura, ambas deben compartir una clave secreta. Pero ¿cómo intercambian esa clave sin que alguien la intercepte? Podrían quedar en persona, hablar en voz baja y pasarse la clave escrita en un papel, aunque no parece un sistema especialmente práctico para proteger Internet.

> 🗒️ **Notas:** 56

