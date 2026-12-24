module Main where

data Proxy a = Proxy

class Determines a b | a -> b

instance Determines x String

determined :: forall a b. Determines a b => Proxy a -> Proxy b
determined _ = Proxy

viaInstance :: forall r. Determines (forall a. a -> a) r => Proxy r -> Proxy String
viaInstance _ = determined (Proxy :: Proxy (forall b. b -> b))

viaGiven :: forall r. Determines (forall a. a -> a) r => Proxy r -> Proxy r
viaGiven _ = determined (Proxy :: Proxy (forall b. b -> b))
