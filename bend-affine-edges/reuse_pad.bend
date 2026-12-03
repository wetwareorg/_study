import Base
import ./Edge.bend as Edge

def reuse(p: Edge.Pad) -> Bool & Bool:
  (Edge.spend_pad(p), Edge.spend_pad(p))
