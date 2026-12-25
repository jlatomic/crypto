# Criptografía post-cuántica (tema 13)

> Panorama y contexto del tema 13 del curso. El código asociado está en
> `crates/cripto-pqc/` (firmas Lamport y firma híbrida compuesta).

## La amenaza cuántica

| Algoritmo de Shor/Grover | Efecto sobre | Consecuencia |
|---|---|---|
| **Shor** (1994) | Factorización y logaritmo discreto | Rompe RSA, DH, ECC — toda la asimétrica clásica, *incluida la que ya está capturada hoy* ("harvest now, decrypt later") |
| **Grover** (1996) | Búsqueda no estructurada | Reduce la seguridad simétrica a la mitad: AES-128 → 64 bits efectivos (roto), **AES-256 sigue seguro**; hashes: SHA-256 queda en 128 bits de colisión-resistencia |

Conclusiones prácticas: los **cifrados simétricos y los MAC con claves
de 256 bits** resisten el futuro cuántico; **toda la asimétrica
clásica** (temas 10-11) necesita reemplazo.

## Los estándares del NIST (2024)

| FIPS | Algoritmo | Tipo | Base matemática |
|---|---|---|---|
| FIPS 203 | **ML-KEM** (Kyber) | KEM (encapsulación de claves) | Retículas (Module-LWE) |
| FIPS 204 | **ML-DSA** (Dilithium) | Firmas digitales | Retículas (Module-LWE/SIS) |
| FIPS 205 | **SLH-DSA** (SPHINCS+) | Firmas digitales | **Solo funciones resumen** |
| (en curso) | Falcon → FN-DSA | Firmas (compactas) | Retículas (NTRU) |

Claves y firmas son **mucho más grandes** que las clásicas (ML-DSA-65:
~3 KB de clave pública, ~3,3 KB de firma frente a los 256 bytes de
Ed25519) y el rendimiento cambia radicalmente. SPHINCS+ es el más lento
y grande pero el de hipótesis más conservadoras: solo exige que la
función resumen sea resistente.

## Firmas hash-based: la familia más madura

La seguridad no depende de conjeturas matemáticas nuevas sino de la
resistencia a la preimagen de la función resumen:

- **Lamport (1979)** — implementado en este repo (`cripto-pqc::lamport`).
  Simple y elegante, pero firma de un solo uso y firma de 8 KB.
- **Winternitz (WOTS+)** — comprime la firma a cambio de más cómputo
  (cadenas de hash en base w).
- **Merkle (MSS)** — un árbol de Merkle sobre muchas claves one-time
  permite firmar varias veces.
- **SPHINCS+ / SLH-DSA** — árbol de Merkle sin estado (stateless),
  combinando todo lo anterior: la firma "hash-based" de producción.

La lección didáctica de la implementación del repo: firmando DOS
mensajes con la misma clave Lamport, el atacante obtiene ambos secretos
de todos los bits donde los digests difieren — la regla *one-time* no
es un detalle, es el esquema entero.

## La migración: híbrido clásico + PQC

Ningún algoritmo PQC ha tenido el escrutinio de décadas de RSA/ECC, así
que la práctica de transición es **combinar ambos** (composite/hybrid):

- KEM híbrido: secreto = KDF(secreto_X25519 ‖ secreto_MLKEM). TLS 1.3
  ya lo despliega (`X25519MLKEM768` en Chrome/Firefox desde 2024).
- Firma híbrida: `validar(RSA/ECDSA) ∧ validar(ML-DSA)` — el repo
  implementa el análogo didáctico con `RSA ∧ Lamport`
  (`cripto-pqc::lamport::firma_hibrida_rsa_mas_lamport`).

Propiedad buscada: el esquema compuesto solo se rompe si se rompen
**ambos** componentes.

## Notas finales

- "Post-cuántico" ≠ "cuántico": nada de esto necesita un ordenador
  cuántico; son algoritmos clásicos que se cree resistentes a ataques
  cuánticos.
- La confidencialidad ya capturada (grabaciones TLS actuales) es
  vulnerable aunque la migración llegue después: la urgencia es real.
- HPC (computación fiable en GPUs/ASICs) y avances en criptoanálisis de
  retículas justifican el híbrido como política permanente, no solo de
  transición.
