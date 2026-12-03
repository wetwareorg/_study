import Base
import ./Edge.bend as Edge
import ./LAWS.bend as Laws

def Laws.bit_attenuation(old, requested):
  match old requested:
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

def Laws.meet_attenuation(old, requested):
  match old requested:
    case Edge.Bits{r, e} Edge.Bits{rq, eq}:
      %Laws.bit_attenuation(r, rq) : {Bool.and(_, Edge.permits(e, Bool.and(e, eq))) == True{} : Bool}
      %Laws.bit_attenuation(e, eq) : {Bool.and(True{}, _) == True{} : Bool}
      {==}

def main() -> Bool & Bool:
  (Edge.spend_nonce(Edge.OfferNonce{}), Edge.spend_pad(Edge.MacPad{}))
