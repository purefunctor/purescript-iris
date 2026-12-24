module Main where

data Cell a = Cell

exchange :: forall a. Cell a -> a -> a
exchange _ value = value

keep :: forall a b. a -> b -> a
keep value _ = value

annotated = (\value -> annotatedPeer value) :: forall a. a -> a

annotatedPeer value = keep value (\_ -> annotated value)

signed :: forall a. a -> a
signed value = signedPeer value

signedPeer value = keep value (\_ -> signed value)

cell = keep Cell (\_ -> swap)

swap :: forall a. a -> a
swap value = exchange cell value

class Show a where
  show :: a -> String

instance Show Int where
  show _ = "int"

contained :: forall a. Show a => a -> Int -> String
contained value count = keep (inner value) (containedPeer count)
  where
  inner :: a -> String
  inner = show

containedPeer count = keep count (contained 1 count)
