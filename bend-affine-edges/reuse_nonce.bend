import Base
import ./Edge.bend as Edge

def reuse(n: Edge.Nonce) -> Bool & Bool:
  (Edge.spend_nonce(n), Edge.spend_nonce(n))
