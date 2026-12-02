# SPEC*

SRC `284726eb18fc81644fd23f34b6bc4d519234772b672072a3e9f9a533f7dfac4d` · trace head `6f77a973593e686ca7180f5df319b40b79dea5101863e25edd6aa95328a73b1c`

> Summary written by the generator from the results; only the claims below were tested.

SigningDomain::new panics on an empty domain and accepts any non-empty string, including whitespace and non-ASCII, storing it unchanged so as_str returns that exact domain. Payload-type bytes are always a leading slash, the domain, and the suffix "/challenge". Two built values are equal exactly when their domain strings are equal. For a fixed non-empty domain, different payloads yield different signing buffers; for any payload, different non-empty domains do too; every buffer ends with the exact payload bytes; and if the domain's UTF-8 length is below 128, the first buffer byte is that length. Claims that payload-type length is always domain length plus 11, that terminal_membrane and membrane_graft use fixed wire domains, and that an empty payload makes the buffer end with varint 0 were ill-formed and did not survive.

## Corroborated (9)

- **empty_domain_panics**: SigningDomain::new panics when given an empty domain string.  
  `forall x0. (x0 = "" -> panics(new(x0)))`
- **nonempty_domain_accepted**: Any non-empty string, including whitespace or non-ASCII text, is accepted by SigningDomain::new.  
  `forall x0. (~(x0 = "") -> succeeds(new(x0)))`
- **as_str_is_domain**: as_str returns exactly the domain string passed to new.  
  `forall x0. (~(x0 = "") -> as_str(new(x0)) = x0)`
- **payload_type_derived**: The payload type bytes are the UTF-8 of a leading slash, the domain, and the suffix "/challenge".  
  `forall x0. (~(x0 = "") -> payload_type(new(x0)) = utf8(concat(concat("/", x0), "/challenge")))`
- **domain_equality**: Two successfully built SigningDomain values are equal exactly when their domain strings are equal.  
  `forall x0. (forall x1. ((~(x0 = "") & ~(x1 = "")) -> (new(x0) = new(x1) <-> x0 = x1)))`
- **buffer_injective_in_payload**: For a fixed non-empty domain, different payloads produce different signing buffers.  
  `forall x0. (forall x1. (forall x2. ((~(x0 = "") & x1 != x2) -> signing_buffer(new(x0), x1) != signing_buffer(new(x0), x2))))`
- **buffer_injective_in_domain**: For any payload, different non-empty domains produce different signing buffers.  
  `forall x0. (forall x1. (forall x2. (((~(x0 = "") & ~(x1 = "")) & x0 != x1) -> signing_buffer(new(x0), x2) != signing_buffer(new(x1), x2))))`
- **buffer_ends_with_payload**: The signing buffer always ends with the exact payload bytes that were passed in.  
  `forall x0. (forall x1. (~(x0 = "") -> ends_with(signing_buffer(new(x0), x1), x1)))`
- **short_domain_first_byte**: If the domain's UTF-8 length is below 128, the first byte of every signing buffer is that length.  
  `forall x0. (forall x1. ((~(x0 = "") & byte_len(x0) < 128) -> first_byte(signing_buffer(new(x0), x1)) = byte_len(x0)))`

## Ill-formed (3)

- **payload_type_len**: The payload-type byte length is always the domain's byte length plus 11.  
  `forall s. (~(s = "") -> (len(payload_type(new(s))) = byte_len(s) + 11))`: unexpected character '+'
- **well_known_domains**: terminal_membrane and membrane_graft use the fixed wire domains ww-terminal-membrane and ww-membrane-graft.  
  `(as_str(terminal_membrane()) = "ww-terminal-membrane") & (as_str(membrane_graft()) = "ww-membrane-graft") & (payload_type(terminal_membrane()) = utf8("/ww-terminal-membrane/challenge")) & (payload_type(membrane_graft()) = utf8("/ww-membrane-graft/challenge"))`: expected a formula at token 0
- **empty_payload_last_byte**: A signing buffer for an empty payload ends with the single-byte varint 0.  
  `forall s. (~(s = "") -> (last_byte(signing_buffer(new(s), empty_bytes())) = 0))`: expected a formula at token 3
