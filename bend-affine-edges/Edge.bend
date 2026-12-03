import Base

type Nonce is Type:
  OfferNonce{}

type Pad is Type:
  MacPad{}

def spend_nonce(n: Nonce) -> Bool:
  match n:
    case OfferNonce{}:
      True{}

def spend_pad(p: Pad) -> Bool:
  match p:
    case MacPad{}:
      True{}

type Rights is Data:
  Bits{read: Bool, edit: Bool}

type Cap is Type:
  Handle{rights: Rights}

def meet(old: Rights, requested: Rights) -> Rights:
  match old requested:
    case Bits{r, e} Bits{rq, eq}:
      Bits{Bool.and(r, rq), Bool.and(e, eq)}

def permits(old: Bool, narrowed: Bool) -> Bool:
  Bool.or(Bool.not(narrowed), old)

def subset(old: Rights, narrowed: Rights) -> Bool:
  match old narrowed:
    case Bits{r, e} Bits{nr, ne}:
      Bool.and(permits(r, nr), permits(e, ne))

def attenuate(c: Cap, requested: Rights) -> Cap:
  match c:
    case Handle{old}:
      Handle{meet(old, requested)}

def rights(c: Cap) -> Rights:
  match c:
    case Handle{r}:
      r
