module Main where

data Nullary = Nullary

infixr 4 type Nullary as +++

data Pair a b = Pair a b

infixr 3 type Pair as ***

type First a b c = a

infixr 5 type First as <#>

data Proxy a = Proxy

class Consume a

instance Consume (Int ??? (a +++ Int *** a))

instance Consume (First Int (a +++ Int *** a))

skipped :: First Int (Int Int)
skipped = skipped

unresolved :: Proxy (Int ??? (Int <#> Int))
unresolved = Proxy

partial :: Proxy (First Int (Int <#> Int))
partial = Proxy
