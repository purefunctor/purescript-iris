module Main where

import Prim.TypeError (class Warn, Beside, Quote, Text)

data Proxy a = Proxy

class Tell a where
  tell :: a -> a -> a

instance Warn (Beside (Text "tell ") (Quote a)) => Tell (Proxy a) where
  tell a _ = a

infixl 4 tell as <+>

operators :: forall a. a -> Int
operators _ = (\proxy -> (\_ -> 0) (proxy <+> proxy <+> proxy)) Proxy
