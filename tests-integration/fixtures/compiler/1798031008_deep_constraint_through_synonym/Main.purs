module Main where

import Prim.Int (class Add)

data Z

data S :: Type -> Type
data S a = S

data Proxy :: Type -> Type
data Proxy a = Proxy

type Ten a = S (S (S (S (S (S (S (S (S (S a)))))))))

type Hundred a = Ten (Ten (Ten (Ten (Ten (Ten (Ten (Ten (Ten (Ten a)))))))))

type Deep = Hundred (Hundred (Hundred Z))

class End

class Countdown (n :: Int) a

instance End => Countdown 0 a
else instance (Add m 1 n, Countdown m a) => Countdown n a

class Move a b

instance Countdown 1100 b => Move Z b
else instance Move a (S b) => Move (S a) b

move :: forall a. Move a Z => Proxy a -> Int
move _ = 0

test :: Int
test = move (Proxy :: Proxy Deep)
