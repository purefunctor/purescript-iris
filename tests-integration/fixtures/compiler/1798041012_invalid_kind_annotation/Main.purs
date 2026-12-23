module Main where

data Proxy a = Proxy

data OfType (f :: Type -> Type) = OfType

data Phantom a = Phantom

data Outside = Outside (OfType (Phantom :: Missing))

data Separate = Separate (Proxy Phantom)

class Describe a where
  describe :: a -> Int

data Box = Box

instance Describe (Box :: Missing) where
  describe _ = 1

described = describe Box

data Number = Number (Int :: Missing)

mismatched = Number "text"
