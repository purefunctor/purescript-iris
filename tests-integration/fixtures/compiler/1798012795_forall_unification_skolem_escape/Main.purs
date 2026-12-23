module Main where

data Box a = Box a

one :: forall b. Box (b -> b) -> b
one boxed = one boxed

make :: forall b. b -> Box (b -> b)
make x = make x

pick :: forall b. Box (forall a. a -> b) -> b
pick boxed = pick boxed

identities :: Box (forall a. a -> a)
identities = Box (\x -> x)

take :: Box (forall a. a -> a) -> Int
take _ = 0

leftForall = one identities
rightForall x = take (make x)
bothForall = pick identities

discard :: forall a. a -> Int
discard _ = 0

oneOf :: forall b. Box (b -> b) -> Int -> b
oneOf boxed x = oneOf boxed x

discarded :: Int
discarded = discard (one identities)

discardedInfix :: Int
discardedInfix = discard (identities `oneOf` 1)
