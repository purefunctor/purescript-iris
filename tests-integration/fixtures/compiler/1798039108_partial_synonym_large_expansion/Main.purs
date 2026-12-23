module Main where

type Identity :: forall k. k -> k
type Identity a = a

type Handler :: Type -> Type
type Handler a = a -> Int

type Wrapped :: Type -> Type
type Wrapped a = { value :: a }

type Twice :: forall k. (k -> k) -> k -> k
type Twice f a = f (f a)

data Box :: Type -> Type
data Box a = Box

identity :: Box (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Identity)))))))))))) Int) -> Int
identity _ = 1

handler :: Box (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Handler)))))))))))) Int) -> Int
handler _ = 1

wrapped :: Box (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Twice (Wrapped)))))))))))) Int) -> Int
wrapped _ = 1
