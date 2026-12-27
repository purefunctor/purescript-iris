module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

mkA :: forall r. Proxy r -> Proxy (a :: Int | r)
mkA _ = Proxy

mkB :: forall r. Proxy r -> Proxy (b :: Int | r)
mkB _ = Proxy

choose :: forall x. x -> x -> x
choose x _ = x

matching p = choose (mkA p) (mkA p)
independent p q = choose (mkA p) (mkB q)
conflicting p = choose (mkA p) (mkB p)
