# CursoCripto_12-13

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

**12 Protocolos de comunicación criptográficos**
**2**

## Diapositiva 3

**Protocolos de comunicación criptográficos**
**3**
**3**
**3**
**3**
**3**
**3**
- Hasta ahora hemos estudiado las principales primitivas y construcciones criptográficas empleadas en la seguridad de la información. Entre ellas se encuentran los sistemas de cifrado simétrico y asimétrico, las funciones resumen, los códigos de autenticación de mensajes, las firmas digitales y los protocolos de acuerdo de claves. También hemos analizado algunas de sus instanciaciones más conocidas y estandarizadas, así como las propiedades de seguridad que proporcionan de manera individual.
- Estas primitivas permiten proteger la información mediante propiedades fundamentales como la confidencialidad, que evita que los datos puedan ser conocidos por entidades no autorizadas; la integridad, que permite detectar modificaciones de la información; la autenticidad, que proporciona garantías sobre la identidad de una entidad o el origen de un mensaje; y el no repudio, que permite atribuir determinadas operaciones a una entidad mediante mecanismos como las firmas digitales. Sin embargo, una primitiva criptográfica aislada no suele ser suficiente para proteger un sistema o una comunicación completa.

> 🗒️ **Notas:** 3

## Diapositiva 4

**Protocolos de comunicación criptográficos**
**4**
**4**
**4**
**4**
**4**
**4**
- En una aplicación real, las primitivas deben combinarse siguiendo una secuencia de operaciones y un conjunto de reglas bien definido. Por ejemplo, para establecer una comunicación segura, dos participantes pueden necesitar autenticarse, negociar algoritmos, acordar una clave de sesión, confirmar que ambos han obtenido la misma clave y emplearla posteriormente para proteger los mensajes intercambiados. El conjunto ordenado de estos mensajes, cálculos y comprobaciones constituye un protocolo criptográfico.
- Un protocolo criptográfico puede definirse como un conjunto de reglas que especifica cómo deben interactuar dos o más participantes mediante el intercambio de mensajes y el uso de operaciones criptográficas. La especificación del protocolo determina qué información genera cada participante, qué claves utiliza, qué mensajes transmite, qué comprobaciones realiza y cómo debe reaccionar ante errores o mensajes inesperados. Su objetivo es alcanzar determinadas propiedades de seguridad incluso cuando la comunicación tiene lugar a través de un canal controlado por un adversario.

> 🗒️ **Notas:** 4

## Diapositiva 5

**Protocolos de comunicación criptográficos**
**5**
**5**
**5**
**5**
**5**
**5**
- Por tanto, la seguridad de un protocolo no depende únicamente de que sus primitivas criptográficas sean seguras. También depende de la manera en que estas se combinan, del orden de los mensajes, de la vinculación entre identidades, claves y sesiones, de la generación de valores aleatorios y de la gestión del ciclo de vida de las claves.

> 🗒️ **Notas:** 5

## Diapositiva 6

**Ejercicios**
**6**
**6**
**6**
**6**
**6**
**6**
- Alice y Bob quieren comunicarse de forma segura a través de un canal inseguro dónde atacantes activos pueden ver, modificar, e inyectar mensajes falsos. Ya hemos aprendido las principales primitivas y construcciones criptográficas, y como utilizarlas de forma segura.
- Diseña un protocolo de comunicación segura describiendo el material criptográfico que deben tener precompartido, y como deben de interaccionar entre sí las primitivas criptográficas para establecer un canal seguro.
- Toma como premisa que un atacante no puede leer ni modificar el material criptográfico que está en el lado de Alice ni en el de Bob.

> 🗒️ **Notas:** 6

## Diapositiva 7

**Ejercicios**
**7**
**7**
**7**
**7**
**7**
**7**

> 🗒️ **Notas:** 7

## Diapositiva 8

**Protocolos de comunicación criptográficos**
**8**
**8**
**8**
**8**
**8**
**8**
**Modelos de ataque a protocolos de comunicación punto a punto**
**Hay tres principalmente, del más débil al más fuerte son:**
- El adversario en red: el adversario es capaz de escuchar las comunicaciones, modificarlas, e inyectar mensajes a su elección.
- Filtrado de secretos temporales: El adversario es capaz de leer los secretos temporales generados en una sesión de comunicación.
- Corrupción total: El adversario puede leer todos los secretos en los dos extremos adicionalmente a lo anterior.

> 🗒️ **Notas:** 8

## Diapositiva 9

**Protocolos de comunicación criptográficos**
**9**
**9**
**9**
**9**
**9**
**9**
**Metas de seguridad en protocolos de comunicación segura punto a punto**
- Protección frente a replay: Un mensaje válido no puede reutilizarse, de manera que un atacante no pueda recolectar mensajes válidos, y enviarlos en un futuro para provocar una reacción en alguno de los dos extremos.
- Orden y Contexto: Los mensajes están ligados a la sesión concreta del protocolo entre dos extremos dentro de una red de extremos, si intentas replicar la misma sesión entre dos extremos diferentes, debería de ser imposible.
- Separación de claves: diferentes algoritmos criptográficos siempre deben de utilizar claves totalmente independientes, de manera que, aunque se comprometa la clave de un algoritmo, esto no afecte a las demás funcionalidades criptográficas.
- Forward secrecy: La revelación actual de todo el material criptográfico en uno de los dos extremos, no debe de permitir descifrar conversaciones previas, de tal manera que, si un atacante compromete un extremo en el momento  , todos los mensajes previos a  siguen permaneciendo protegidos.

> 🗒️ **Notas:** 9

## Diapositiva 10

**Protocolos de comunicación criptográficos**
**10**
**10**
**10**
**10**
**10**
**10**
**Metas de seguridad en protocolos de comunicación segura punto a punto**
- Seguridad post-compromiso: Un sistema debe de ser capaz de recuperar la seguridad incluso después de que un atacante haya sido capaz de observar el estado criptográfico interno de uno de los extremos durante un instante de tiempo .
- Aleatoriedad y nonces seguros: El protocolo dispone de un generador de números aleatorios seguro, y de una gestión de nonces responsable.
- Autenticación mutua: Los dos extremos deben de ser capaces de autenticar de forma única a el otro extremo antes de iniciar la comunicación.
- Control de claves de sesión: Ninguno de los dos extremos debe de ser capaz de elegir las claves de sesión utilizadas de forma totalitaria.

> 🗒️ **Notas:** 10

## Diapositiva 11

**Protocolos de comunicación criptográficos**
**11**
**11**
**11**
**11**
**11**
**11**
**PKI**
- Una PKI (Public Key Infrastructure) es el marco formal matemático, normativo y procedimental que resuelve el problema fundamental de la criptografía asimétrica en canales abiertos: vincular de forma no repudiable una identidad verificada con una clave pública mediante firmas digitales emitidas por Autoridades de Certificación jerárquicas (CA).
- Como hemos visto hasta ahora, en la criptografía asimétrica, dos partes generan un par de claves dónde la clave privada se mantiene en secreto, y la clave pública se distribuye libremente, el problema es que esta distribución de claves, si no se protege con otros mecanismos, un receptor no tiene ninguna garantía de que la clave pública de verificación de firma recibida pertenece a la entidad con la que quiere comunicarse.

> 🗒️ **Notas:** 11

## Diapositiva 12

**Protocolos de comunicación criptográficos**
**12**
**12**
**12**
**12**
**12**
**12**
**PKI**
- Por ejemplo, cuándo un cliente pide la clave pública de verificación de firma al servidor para posteriormente hacer un DH autenticado, un adversario activo puede simplemente inyectar su propia clave pública, y después mandar al cliente mensajes falsificados que el cliente aceptará, tal que:
- El cliente no podría hacer nada, y pensaría que los mensajes que el adversario le está mandando son verdaderos, ya que, al verificar su firma con la clave pública inyectada, el resultado siempre verificaría correctamente el mensaje. Este es el problema que PKI soluciona

> 🗒️ **Notas:** 12

## Diapositiva 13

**Protocolos de comunicación criptográficos**
**13**
**13**
**13**
**13**
**13**
**13**
**PKI: autoridades de certificación**
- La raíz de una PKI son las autoridades de certificación (CA), Una autoridad de certificación es una entidad que todos los nodos de una red damos como fiable, esta posee un par de claves  correspondientes a un algoritmo de firma digital seguro , con las que firma y con ello autoriza certificados.
- Un certificado no es más que un documento firmado digitalmente con una clave privada  correspondiente a una CA que vincula una clave pública  de un algoritmo de firma  , con una entidad. Es algo así como si la CA estuviera diciendo: “garantizo que esta clave pública del certificado pertenece a la identidad mencionada en el certificado”, y cualquiera con la clave pública  de la CA pudiera verificarlo con la verificación  del algoritmo de firma  usado para firmar el certificado.

> 🗒️ **Notas:** 13

## Diapositiva 14

**Protocolos de comunicación criptográficos**
**14**
**14**
**14**
**14**
**14**
**14**
**PKI: autoridades de certificación**
- De esta manera si un adversario intentara suplantar el certificado con la clave pública de la identidad correspondiente, y la firma de la CA, sucedería lo siguiente:

> 🗒️ **Notas:** 14

## Diapositiva 15

**Protocolos de comunicación criptográficos**
**15**
**15**
**15**
**15**
**15**
**15**
**PKI: autoridades de certificación**
- La CA es quién tiene la potestad de firmar certificados y con ello autorizar claves públicas asociadas a entidades. Cuando un servidor quiera poder ofrecer un servicio, lo primero que debe de hacer es ir a una CA, y pedirle un certificado que valide que la clave pública del servidor efectivamente pertenece al servidor.
- Esto nos lleva a la muy obvia siguiente pregunta:
- ¿Y la CA como comparte su clave pública con los clientes?

> 🗒️ **Notas:** 15

## Diapositiva 16

**Protocolos de comunicación criptográficos**
**16**
**16**
**16**
**16**
**16**
**16**
**PKI: autoridades de certificación**
- Pues resulta que una CA no necesita compartir su clave pública, ya que las claves públicas de las CAs más importantes suelen venir hardcodeadas en el software que utiliza el cliente para comunicarse con la red correspondiente, a esto se le llama un trust anchor o ancla de confianza (La mayoría de los sistemas operativos modernos tienen una base de datos con anclas de confianza de CAs raíz). Así que sí, SIEMPRE tiene que haber material criptográfico precompartido, lo que nos permite la infraestructura PKI es que este material sea el mínimo posible, ya que solo necesitas tener las claves públicas de verificación de firma de la CAs más importantes para poder comunicarte de forma segura con cualquier servidor que tenga un certificado legítimo.
- Dentro de toda esta infraestructura, la clave más crítica, es la clave de firma privada de la CA. Ya que si un adversario consiguiera esta clave podría simplemente emitir un certificado válido de su clave pública, asociada a la identidad que el quisiera, con ello podría realizar ataques man in the middle con cualquier cliente ya que este no sería capaz de detectar que la clave pública que ha recibido no pertenece realmente al servidor con el que quiere establecer una comunicación.

> 🗒️ **Notas:** 16

## Diapositiva 17

**Protocolos de comunicación criptográficos**
**17**
**17**
**17**
**17**
**17**
**17**
**PKI: autoridades de certificación: jerarquía de CAs**
- En las redes PKI dónde hay un gran número de clientes y servidores, se deben de emitir muchos certificados, por lo que se establece lo que se conoce como una jerarquía de autoridades de certificados, la cual funciona de la siguiente manera:

> 🗒️ **Notas:** 17

## Diapositiva 18

**Protocolos de comunicación criptográficos**
**18**
**18**
**18**
**18**
**18**
**18**
**PKI: autoridades de certificación: jerarquía de CAs**
- CA raíz: Es el punto de confianza inicial de la infraestructura, su clave pública debe de ser conocida por todos los clientes, su certificado que contiene esta clave pública es autofirmado, por lo que sujeto y emisor son la misma entidad, este certificado es lo que llamaríamos trust anchor. Una CA raíz solo emite certificados de CAs intermedias durante ceremonias controladas.
- CA intermedia: Tiene un certificado firmado por una CA raíz, y a su vez autoriza certificados de CAs emisoras, se suelen usar para segmentar la red (departamentos, entornos, equipos), de manera que, si se filtra su clave privada, solo se rompe la confianza en una parte de la red, y así minimizar los costes de volver a establecer una cadena de confianza.
- CA emisora: poseen un certificado firmado por una CA intermedia, y son las que hacen el trabajo cotidiano, estas están conectadas a la red siempre, y emiten certificados con su clave privada a los servidores que se lo pidan (páginas webs, usuarios, dispositivos IoT, aplicaciones, teléfonos móviles)

> 🗒️ **Notas:** 18

## Diapositiva 19

**Protocolos de comunicación criptográficos**
**19**
**19**
**19**
**19**
**19**
**19**
**PKI: certificados**
- El formato de certificado más importante y estandarizado hoy en día es el llamado X.509, este contiene datos sobre:
- Versión del formato X.509 (v1, v2 o v3).
- Número de serie: identificador asignado por una CA que identifica de forma única el certificado dentro del conjunto de certificados emitidos por esta CA.
- Algoritmo de firma del certificado (por ejemplo, ECDSA-secp256r1 with SHA256)
- Nombre del emisor: identifica a la CA que emitió el certificado.
- Periodo de validez: dos fechas, una indica a partir de que momento el certificado es válido, y otra indica cuándo caduca.
- Entidad que autentica: nombre de la identidad a la que el certificado autentica (una empresa, una organización, otra CA, un servidor, etc)
- Algorítmo y clave pública de verificación de firma de la entidad que autentica el certificado.
- Codificación del certificado (DER, PEM)
- Extensiones de uso
- Firma de la CA que emite el certificado

> 🗒️ **Notas:** 19

## Diapositiva 20

**Protocolos de comunicación criptográficos**
**20**
**20**
**20**
**20**
**20**
**20**
**PKI: certificados**
- Por ejemplo, si en nuestro Linux mostramos el certificado de google.com, nos saldrá lo siguiente:
- Esto sucede porque los certificados x.509 se suelen transmitir en formato PEM, que es una codificación en base64

> 🗒️ **Notas:** 20

## Diapositiva 21

**Protocolos de comunicación criptográficos**
**21**
**21**
**21**
**21**
**21**
**21**
**PKI: certificados**
- Si utilizamos un comando de alguna librería TLS como por ejemplo openSSL para decodificarlo, nos saldrá lo siguiente:

> 🗒️ **Notas:** 21

## Diapositiva 22

**Protocolos de comunicación criptográficos**
**22**
**22**
**22**
**22**
**22**
**22**
**PKI: certificados**
**Al final estaría la segunda sección que sería la firma del certificado:**

> 🗒️ **Notas:** 22

## Diapositiva 23

**Ejercicios**
**23**
**23**
**23**
**23**
**23**
**23**
- ¿Por qué en la práctica no se utiliza directamente la CA raíz para emitir certificados sobre las claves públicas de los servidores?.
- ¿Quién firma el certificado de una CA raíz?
- ¿Qué campo del certificado X.509 vincula criptográficamente el certificado con la CA que lo emitió?
- ¿Es posible establecer un canal seguro entre un cliente y un servidor en una red PKI sin tener ningún tipo de material criptográfico precompartido?
- En una infraestructura PKI con tres niveles de certificación: CA raíz, CA intermedia y CA emisora, ¿qué proceso sigue un cliente para verificar la validez de un certificado de servidor emitido por la CA emisora antes de establecer una comunicación con dicho servidor?.
- ¿Qué habría que hacer en una red PKI si se filtra el valor de la clave privada de una CA intermedia?

> 🗒️ **Notas:** 23

## Diapositiva 24

**Protocolos de comunicación criptográficos**
**24**
**24**
**24**
**24**
**24**
**24**
**TLS**
- El protocolo Transport Layer Security (TLS) es la raíz de toda la seguridad de internet ya que este protege las conexiones entre clientes y servidores, ya sea una página web, una aplicación de escritorio, una app móvil, un servidor de un videojuego, cualquiera basa su seguridad de comunicación en TLS. Sin TLS, internet simplemente no sería seguro.
- TLS es agnóstico a la aplicación, esto significa que lo puedes usar tanto en servicios web, como en cualquier sistema dónde un ordenador necesita comunicarse con un servidor remoto. Por ejemplo, TLS se utiliza mucho en comunicaciones tipo IoT.
- TLS es la S en las páginas webs tipo HTTPS, y el candado que aparece en la barra del navegador web que indica que la página web es segura. Inicialmente se creo para proporcionar una navegación segura en plataforma de compra on-line para proteger los datos personales del cliente, así como el número de su tarjeta de crédito, PIN, etc.

> 🗒️ **Notas:** 24

## Diapositiva 25

**Protocolos de comunicación criptográficos**
**25**
**25**
**25**
**25**
**25**
**25**
**TLS**
- Para garantizar su adopción como estándar, TLS fue diseñado con una serie de requisitos fundamentales: eficiencia, interoperabilidad, extensibilidad y versatilidad.
- En primer lugar, debía ofrecer un rendimiento muy cercano al de una comunicación sin TLS, ya que una reducción significativa de la eficiencia podría desincentivar su uso al ralentizar aplicaciones y servicios web.
- Asimismo, el protocolo tenía que ser interoperable, permitiendo su ejecución en diferentes plataformas de hardware y sistemas operativos. También se concibió como un protocolo extensible, capaz de adaptarse a la incorporación de nuevos algoritmos criptográficos que pudieran surgir en el futuro.
- Por último, debía ser versátil, es decir, no estar vinculado a una aplicación específica, de modo que pudiera emplearse en una amplia variedad de servicios y entornos de comunicación.

> 🗒️ **Notas:** 25

## Diapositiva 26

**Protocolos de comunicación criptográficos**
**26**
**26**
**26**
**26**
**26**
**26**
**TLS**
**TLS está compuesto de básicamente dos protocolos:**
- El “handshake” el cual es un intercambio de claves simétricas que establece las claves compartidas entre los dos extremos.
- El “record protocol” que describe como utilizar esas claves compartidas para proteger los datos en tránsito.

> 🗒️ **Notas:** 26

## Diapositiva 27

**Protocolos de comunicación criptográficos**
**27**
**27**
**27**
**27**
**27**
**27**
**TLS 1.3: handshake**
**El handshake en el estándar actual de TLS 1.3 funciona tal que:**

> 🗒️ **Notas:** 27

## Diapositiva 28

**Protocolos de comunicación criptográficos**
**28**
**28**
**28**
**28**
**28**
**28**
**TLS 1.3: record protocol**
- Una vez que el cliente y el servidor han completado el handshake, calculado un secreto compartido mediante Diffie-Hellman y derivado las claves criptográficas necesarias, comienza la fase de intercambio seguro de datos. A partir de este momento, toda la información intercambiada viaja cifrada y autenticada mediante algoritmos de cifrado simétrico, mucho más eficientes que los algoritmos de clave pública utilizados durante el establecimiento de la conexión.
- TLS 1.3 simplifica considerablemente el diseño de versiones anteriores y restringe el número de suites criptográficas permitidas, eliminando algoritmos considerados inseguros o poco eficientes. Las suites soportadas por el estándar son las siguientes:
- TLS_AES_128_GCM_SHA256
- TLS_AES_256_GCM_SHA384
- TLS_CHACHA20_POLY1305_SHA256
- TLS_AES_128_CCM_SHA256
- TLS_AES_128_CCM_8_SHA256

> 🗒️ **Notas:** 28

## Diapositiva 29

**Protocolos de comunicación criptográficos**
**29**
**29**
**29**
**29**
**29**
**29**
**TLS 1.3: record protocol**
- La suite más extendida actualmente es TLS_AES_128_GCM_SHA256, ya que ofrece un excelente equilibrio entre seguridad y rendimiento. Aunque AES-256 proporciona una mayor longitud de clave, AES-128 sigue considerándose criptográficamente seguro frente a los ataques conocidos y suele presentar un menor coste computacional. Por este motivo, es la opción predeterminada en la mayoría de los navegadores web y servidores modernos.
- Por otro lado, TLS_CHACHA20_POLY1305_SHA256 se ha convertido en una alternativa muy importante para dispositivos móviles y procesadores que no disponen de aceleración hardware para AES. En estos entornos puede ofrecer un rendimiento superior manteniendo un nivel de seguridad equivalente. Los algoritmos basados en CCM tienen una presencia mucho más limitada y suelen emplearse en dispositivos embebidos y entornos con restricciones de recursos, como aplicaciones relacionadas con el IoT.
- Durante la transmisión, los datos de aplicación se dividen en registros (TLS Records). Cada registro es cifrado individualmente utilizando una clave de sesión y un valor único (nonce del AEAD elegido), además se incluye un contador para prevenir ataques de replay.

> 🗒️ **Notas:** 29

## Diapositiva 30

**Protocolos de comunicación criptográficos**
**30**
**30**
**30**
**30**
**30**
**30**
**TLS 1.3: record protocol**

> 🗒️ **Notas:** 30

## Diapositiva 31

**Ejercicios**
**31**
**31**
**31**
**31**
**31**
**31**
- Analiza las metas de seguridad de TLS respecto a el modelo de ataque “el adversario en red”

> 🗒️ **Notas:** 31

## Diapositiva 32

**Protocolos de comunicación criptográficos**
**32**
**32**
**32**
**32**
**32**
**32**
**PSK-AKA**
- Un Pre Shared Key Authenticated Key Agreement (AKA) utiliza primitivas simétricas exclusivamente para establecer las claves clave de sesión, al solo utilizar primitivas simétricas, necesita si o sí tener una clave simétrica pre-compartida (Esta se suele llamar “PSK” de Pre Shared Key).
- Este Key Agreement substituiría a la fase de “handshake” en TLS, es decir, establece una manera de establecer una clave de sesión para cifrar los mensajes de comunicación, y una autenticación mutua mediante una clave simétrica precompartida.
- Un ejemplo de este tipo de protocolos es el utilizado en las redes móviles 4G/5G, funciona de la siguiente manera:

> 🗒️ **Notas:** 32

## Diapositiva 33

**Protocolos de comunicación criptográficos**
**33**
**33**
**33**
**33**
**33**
**33**
**PSK-AKA**

> 🗒️ **Notas:** 33

## Diapositiva 34

**Ejercicios**
**34**
**34**
**34**
**34**
**34**
**34**
- Analiza el protocolo previamente descrito respecto a que metas de seguridad cumple.
- Modifica el protocolo previamente descrito usando solo criptografía simétrica para que cumpla el mayor número de metas de seguridad posible.
- Sobre que casos de uso es mejor utilizar TLS, y sobre que casos de uso es mejor utilizar un protocolo tipo PSK-AKA

> 🗒️ **Notas:** 34

## Diapositiva 35

**Protocolos de comunicación criptográficos**
**35**
**35**
**35**
**35**
**35**
**35**
**Double-Ratchet**
- El Double Ratchet Algorithm es un protocolo criptográfico usado por apps de mensajería como WhatsApp o Signal que proporciona de la forma más segura posible tanto forward secrecy como seguridad post-compromiso. Actúa en la misma fase del “record protocol” de TLS, es decir, después de la autenticación mutua y el establecimiento de un secreto compartido.  Actualmente es de los protocolos de comunicación criptográficos más seguros que existen.
- Garantiza de forma perfecta forward secrecy y seguridad post compromiso

> 🗒️ **Notas:** 35

## Diapositiva 36

**Protocolos de comunicación criptográficos**
**36**
**36**
**36**
**36**
**36**
**36**
**Double-Ratchet: Symmetric Ratchet**
- Double-Ratchet utiliza una KDF que debe comportarse como una PRF para formar una estructura criptográfica llamada KDF-chain. Utilizamos el término KDF-chain cuando parte del resultado de una función KDF se utiliza como clave de salida y otra parte se emplea para sustituir la clave KDF, que a su vez puede utilizarse con otra entrada.

> 🗒️ **Notas:** 36

## Diapositiva 37

**Protocolos de comunicación criptográficos**
**37**
**37**
**37**
**37**
**37**
**37**
**Double-Ratchet: Symmetric Ratchet**
**Una KDF-chain tiene las siguientes propiedades:**
- Indistinguibilidad: las claves de salida “output key” parece claves aleatorias para un adversario que no tiene conocimiento de las “KDF keys”, incluso si el adversario puede controlar los “secret inputs”.
- Forward Secrecy: Las claves de salida del pasado parecen aleatorias para un adversario que conoce la clave KDF en un momento dado.
- Seguridad Post-Compromiso: Las claves de salida futuras parecen aleatorias para un atacante que conozca la clave del KDF en un momento dado, siempre que las entradas futuras hayan aportado suficiente entropía.

> 🗒️ **Notas:** 37

## Diapositiva 38

**Protocolos de comunicación criptográficos**
**38**
**38**
**38**
**38**
**38**
**38**
**Double-Ratchet: Symmetric Ratchet**
**Una KDF-chain tiene las siguientes propiedades:**
- Indistinguibilidad: las claves de salida “output key” parece claves aleatorias para un adversario que no tiene conocimiento de las “KDF keys”, incluso si el adversario puede controlar los “secret inputs”.
- Forward Secrecy: Las claves de salida del pasado parecen aleatorias para un adversario que conoce la clave KDF en un momento dado.
- Seguridad Post-Compromiso: Las claves de salida futuras parecen aleatorias para un atacante que conozca la clave del KDF en un momento dado, siempre que las entradas futuras hayan aportado suficiente entropía.

> 🗒️ **Notas:** 38

## Diapositiva 39

**Protocolos de comunicación criptográficos**
**39**
**39**
**39**
**39**
**39**
**39**
**Double-Ratchet: Symmetric Ratchet**
- En una sesión de “Double Ratchet” entre Alicia y Bob, cada parte almacena una clave KDF para tres cadenas: una cadena raíz, una cadena de envío y una cadena de recepción (la cadena de envío de Alicia coincide con la cadena de recepción de Bob, y viceversa).
- A medida que Alicia y Bob intercambian mensajes, también intercambian nuevas claves públicas de Diffie-Hellman, y los secretos de salida de Diffie-Hellman se convierten en las entradas de la cadena raíz. Las claves de salida de la cadena raíz se convierten en nuevas claves KDF para las cadenas de envío y recepción. A esto se le denomina “Diffie-Hellman Ratchet”.
- Las cadenas de envío y recepción avanzan a medida que se envía y se recibe cada mensaje. Sus claves de salida se utilizan para cifrar y descifrar mensajes. A esto se le denomina “symmetric key Ratchet”.

> 🗒️ **Notas:** 39

## Diapositiva 40

**Protocolos de comunicación criptográficos**
**40**
**40**
**40**
**40**
**40**
**40**
**Double-Ratchet: Diffie-Hellman Ratchet**
- Si un atacante roba las claves de cadena de envío y recepción de una de las partes, podrá calcular todas las claves de los mensajes futuros y descifrar todos esos mensajes. Para evitarlo, el “Double Ratchet” combina el mecanismo de ratchet de clave simétrica con un mecanismo de ratchet DH que actualiza las claves de cadena basándose en los resultados de Diffie-Hellman.
- Para implementar el ratchet DH, cada parte genera un par de claves DH (una clave pública y una clave privada de Diffie-Hellman) que se convierte en su par de claves de ratchet actual. Cada mensaje de cualquiera de las partes comienza con una cabecera que contiene la clave pública de ratchet actual del remitente. Cuando se recibe una nueva clave pública de ratchet de la parte remota, se lleva a cabo un paso de ratchet DH que sustituye el par de claves de ratchet actual de la parte local por un nuevo par de claves.
- Esto da lugar a un comportamiento de “ping-pong”, ya que las partes se turnan para sustituir los pares de claves de ratchet. Un intruso que comprometa brevemente a una de las partes podría averiguar el valor de una clave privada de ratchet actual, pero esa clave privada acabará siendo sustituida por otra que no haya sido comprometida. En ese momento, el cálculo de Diffie-Hellman entre los pares de claves de ratchet definirá un resultado DH desconocido para el atacante.

> 🗒️ **Notas:** 40

## Diapositiva 41

**Protocolos de comunicación criptográficos**
**41**
**41**
**41**
**41**
**41**
**41**
**Double-Ratchet: Diffie-Hellman Ratchet**

> 🗒️ **Notas:** 41

## Diapositiva 42

**Protocolos de comunicación criptográficos**
**42**
**42**
**42**
**42**
**42**
**42**
**Double-Ratchet: Diffie-Hellman Ratchet**

> 🗒️ **Notas:** 42

## Diapositiva 43

**Protocolos de comunicación criptográficos**
**43**
**43**
**43**
**43**
**43**
**43**
**Double-Ratchet: Diffie-Hellman Ratchet**

> 🗒️ **Notas:** 43

## Diapositiva 44

**Protocolos de comunicación criptográficos**
**44**
**44**
**44**
**44**
**44**
**44**
**Double-Ratchet: Diffie-Hellman Ratchet**

> 🗒️ **Notas:** 44

## Diapositiva 45

**Protocolos de comunicación criptográficos**
**45**
**45**
**45**
**45**
**45**
**45**
**Double-Ratchet: Diffie-Hellman Ratchet**

> 🗒️ **Notas:** 45

## Diapositiva 46

**13 Criptografía postcuántica**
**46**

## Diapositiva 47

**Criptografía Postcuántica**
**47**
**47**
**47**
**47**
**47**
**47**
- Para protegerse contra el riesgo que supone la computación cuántica, han desarrollado algoritmos de clave pública con seguridad resistente a ordenadores cuánticos- En 2017 el NIST inició un proceso para estandarizar algoritmos criptográficos postcuánticos, los cuales fueron anunciados como parte de un nuevo estándar en 2022.

> 🗒️ **Notas:** 47

## Diapositiva 48

**Criptografía Postcuántica**
**48**
**48**
**48**
**48**
**48**
**48**
**Computadora cuántica**
- Aunque en teoría se podrían construir ordenadores cuánticos, no sabemos cuándo habrá un ordenador cuántico funcional, hoy en día el ordenador cuántico más potente es el “Condor” de IBM con un total de 1121 qubits inestables (análogo a los bits en un ordenador convencional). Para poder romper un algoritmo de criptografía de clave pública clásico como RSA necesitaríamos millones de qubits estables durante semanas, y parece ser que hoy en día estamos muy muy lejos de alcanzar ese punto.
- La gran dificultad de construir ordenadores cuánticos radica en la dificultad de disponer de partículas extremadamente pequeñas que actúen como qubits. Dado que los qubits deben de ser tan pequeños, también son extremadamente frágiles. Deben mantenerse a temperaturas cercanas a los 0 grados Kelvin para mantenerse estables, e incluso a temperaturas cercanas a el cero absoluto, se degradan rápidamente y dejan de ser útiles.

> 🗒️ **Notas:** 48

## Diapositiva 49

**Criptografía Postcuántica**
**49**
**49**
**49**
**49**
**49**
**49**
**Computadora cuántica**
- Otro reto es el entorno, elementos como el calor y los campos magnéticos pueden afectar a el estado de los qubits y provocar errores de cálculo, en teoría es posible corregir estos errores, pero en la práctica resulta muy difícil de hacer ya que esta corrección requiere códigos cuánticos de corrección de errores que a su vez exige muchos más qubits adicionales.
- Muchos expertos en la materia consideran que construir un ordenador cuántico es un reto del mismo calibre que llevar una nave espacial a Marte y establecer allí una colonia habitable. El punto es que a día de hoy no se sabe con ciencia cierta cuándo tendremos ordenadores cuánticos capaces de romper la criptografía asimétrica clásica.

> 🗒️ **Notas:** 49

## Diapositiva 50

**Criptografía Postcuántica**
**50**
**50**
**50**
**50**
**50**
**50**
**Computadora cuántica**
- Aun así, en los diferentes sistemas criptográficos desplegados, ya se está iniciando un proceso de migración hacía algoritmos postcuánticos, esto se debe a dos amenazas:
- Los sistemas deben de estar migrados a criptografía postcuántica antes de que exista un ordenador cuántico capaz de romper los algoritmos clásicos.
- Diferentes agencias de inteligencia están guardando grandes cantidades de datos cifrados con criptografía clásica con la esperanza de que en un futuro lejano podrán descifrar los datos gracias a un ordenador cuántico, esto es conocido como: “store now, decrypt later”.

> 🗒️ **Notas:** 50

## Diapositiva 51

**Criptografía Postcuántica**
**51**
**51**
**51**
**51**
**51**
**51**
**Algoritmo de Shor**
- El algoritmo de Shor es un algoritmo cuántico que causa una aceleración exponencial cuando resuelve el problema de la factorización de números producto de dos primos, el logaritmo discreto, y el logaritmo discreto sobre curvas elípticas. No podrías resolver estos problemas de forma eficiente con un ordenador clásico, pero podrías con un ordenador cuántico y el algoritmo de Shor.
- Esto significa que un ordenador cuántico podría romper todos los algoritmos cuya seguridad recae en los problemas anteriormente descritos, véase RSA, Finite Field Diffie-Hellman, y Elliptic-Curve Diffie-Hellman. En otras palabras, toda la criptografía asimétrica actual quedaría completamente rota.
- Shor transforma los problemas mencionados previamente en la búsqueda del periodo de una función periódica, es decir, encontrar un valor  tal que  . Gracias a las propiedades de la computación cuántica el algoritmo puede determinar este periodo de forma eficiente. Una vez conocido el periodo, es posible derivar una solución para el problema original, ya sea el problema de la factorización o el logaritmo discreto.

> 🗒️ **Notas:** 51

## Diapositiva 52

**Criptografía Postcuántica**
**52**
**52**
**52**
**52**
**52**
**52**
**Algoritmo de Groover**
- El algoritmo de Groover es otro algoritmo que proporciona una aceleración cuántica, tal que puede hacer una búsqueda en un conjunto de  elementos en un tiempo proporcional a  , mientras cualquier algoritmo tardaría un tiempo proporcional a .
- Groover encuentre un valor  entre  posibles valores tal que  , y  para el resto de los valores. Si  valores cumplen , Groover encontrará la solución en un tiempo de  . Ahora considera el hecho de que  puede ser cualquier función, por ejemplo,  sí y solo sí  es iguala a una clave simétrica secreta  tal que  para un par de plaintext-ciphertext conocidos, siendo  un cifrado.

> 🗒️ **Notas:** 52

## Diapositiva 53

**Criptografía Postcuántica**
**53**
**53**
**53**
**53**
**53**
**53**
**Algoritmo de Groover**
- En la práctica esto significa que, si utilizamos AES con claves de 128 bits, con un ordenador cuántico encontrarías la clave en un tiempo proporcional a  en vez de un tiempo proporcional a  que tendríamos con un ordenador clásico.
- La solución es obvia, simplemente usar claves de AES de 256 bits para los que un ordenador cuántico necesitaría un tiempo proporcional a   para encontrar una clave  que cumpla .
- Esto significa que la criptografía simétrica sigue siendo totalmente segura frente a ordenadores cuánticos siempre que se utilicen tamaños de clave seguros frente a la computación cuántica.
- Esto en la práctica nos requiere parametrizaciones que nos den una seguridad clásica de al menos 256 bits en los algoritmos de criptografía simétrica.

> 🗒️ **Notas:** 53

## Diapositiva 54

**Criptografía Postcuántica**
**54**
**54**
**54**
**54**
**54**
**54**
**Criptografía asimétrica post cuántica**
- Como ya hemos demostrado previamente, mientras la criptografía simétrica con tamaños de clave adecuados sigue siendo segura contra ordenadores cuánticos, la criptografía asimétrica quedaría totalmente rota.
- Es por eso por lo que la criptografía postcuántica se centra en el diseño de algoritmos de clave pública que un algoritmo postcuántico no pueda romper. Estos substituirían a los algoritmos asimétricos que están desplegados actualmente cuya seguridad recae en problemas que el algoritmo de Shor en un ordenador postcuántico funcional puede resolver.

> 🗒️ **Notas:** 54

## Diapositiva 55

**Criptografía Postcuántica**
**55**
**55**
**55**
**55**
**55**
**55**
**Criptografía asimétrica post cuántica: algoritmos**
- En el momento que estoy escribiendo esto hay 3 algoritmos estandarizados por el NIST, 2 de firma digital, y 1 de Key Encapsulation Mechanism (KEM):
- ML-KEM: Module-Lattice KEM construido sobre el algoritmo CRYSTALS-Kyber es un KEM (una construcción criptográfica que se puede ver como un esquema de cifrado asimétrico para claves simétricas) basado en retículos modulares.
- ML-DSA: Un esquema de firma también basado en retículos modulares y construido sobre el algoritmo CRYSTALS-Dilithium.
- SLH-DSA: Esquema de firma que basa su seguridad en las propiedades de una función de hash criptográfica.

> 🗒️ **Notas:** 55

## Diapositiva 56

**Criptografía Postcuántica**
**56**
**56**
**56**
**56**
**56**
**56**
**Criptografía asimétrica post cuántica: algoritmos**
- También están estandarizados por otras entidades de estandarización, o recomendados:
- FRODO-KEM: También es un esquema de encapsulación de claves que a diferencia de ML-KEM trabaja sin estructura matemática algebraica.
- FN-DSA: También basado en retículos modulares, destaca por tener tamaños de clave más pequeños que ML-DSA consiguiendo un nivel de seguridad similar.
- XMSS: Al igual de SLH-DSA su seguridad se basa en funciones de hash criptográficas, pero es statefull, y tiene un límite de firmas por clave privada. Esta recomendada para esquemas criptográficos dónde la firma ocurre pocas veces, pero la verificación de la firma ocurre mucho.

> 🗒️ **Notas:** 56

## Diapositiva 57

**Criptografía Postcuántica**
**57**
**57**
**57**
**57**
**57**
**57**
**Criptografía asimétrica post cuántica: tamaños de clave**

> 🗒️ **Notas:** 57

## Diapositiva 58

**Criptografía Postcuántica**
**58**
**58**
**58**
**58**
**58**
**58**
**Criptografía asimétrica post cuántica: tamaños de clave**

> 🗒️ **Notas:** 58

## Diapositiva 59

**Criptografía Postcuántica**
**59**
**59**
**59**
**59**
**59**
**59**
**Criptografía asimétrica post cuántica: Conclusiones**
- Una de las características más visibles de la criptografía postcuántica es el aumento significativo del tamaño de las claves, firmas y mensajes criptográficos respecto a los algoritmos clásicos basados en RSA o curvas elípticas. Mientras que una clave pública de Ed25519 ocupa únicamente 32 bytes y una firma alrededor de 64 bytes, los esquemas postcuánticos más prometedores suelen requerir claves públicas de varios cientos o miles de bytes y firmas que pueden alcanzar varios kilobytes, e incluso decenas de kilobytes en el caso de los esquemas basados en funciones hash como SLH-DSA.
- Este incremento de tamaño tiene un impacto directo en la implementación de protocolos y sistemas reales. En infraestructuras TLS, certificados digitales, VPN, IoT o sistemas de firma de código, el aumento del tamaño de las claves y firmas implica mayor consumo de ancho de banda, más memoria para almacenamiento y caché, y un incremento del tiempo de transmisión durante los procesos de autenticación e intercambio de claves. Aunque los algoritmos seleccionados por NIST han demostrado ser prácticos y eficientes desde el punto de vista computacional, la gestión de estos tamaños se ha convertido en uno de los principales retos de la migración postcuántica.

> 🗒️ **Notas:** 59

## Diapositiva 60

**Criptografía Postcuántica**
**60**
**60**
**60**
**60**
**60**
**60**
**Criptografía asimétrica post cuántica: Conclusiones**
- Por este motivo, la elección de un esquema postcuántico no depende únicamente de su nivel de seguridad. Algoritmos como ML-DSA ofrecen un equilibrio razonable entre tamaño y rendimiento, Falcon/FN-DSA destaca por sus firmas especialmente compactas, mientras que SLH-DSA proporciona un enfoque muy conservador desde el punto de vista criptográfico a costa de firmas considerablemente más grandes. En la práctica, la adopción de criptografía postcuántica exige evaluar cuidadosamente el compromiso entre seguridad, rendimiento, consumo de recursos y restricciones operativas de cada entorno de despliegue.

> 🗒️ **Notas:** 60

