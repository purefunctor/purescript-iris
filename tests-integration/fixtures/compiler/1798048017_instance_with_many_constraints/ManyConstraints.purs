module ManyConstraints where

data Z

data S :: Type -> Type
data S n

type Four n = S (S (S (S n)))

type Sixteen = Four (Four (Four (Four Z)))

class Double n

instance Double Z
instance (Double n, Double n) => Double (S n)

data Proxy :: Type -> Type
data Proxy a = Proxy

double :: forall n. Double n => Proxy n -> Int
double _ = 0

test :: Int
test = double (Proxy :: Proxy Sixteen)
