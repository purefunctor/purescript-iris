module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data W :: forall k (a :: k). Proxy a
foreign import data Eql :: forall k. k -> k -> Type
foreign import data Q :: Type -> Type
foreign import data AnyQ :: forall (a :: Type). Q a

type E r = forall a (b :: Type). Eql a (AnyQ :: Q b) -> r

data Rec :: forall f a. f (W :: Proxy a) -> Type
data Rec x = End | Rec (Rec x)

data Split :: forall a. Proxy a -> forall b. Eql a (W :: Proxy b) -> Type
data Split x y = Split (Split x y)

data Expanded :: E Type
data Expanded x = Expanded (Expanded x)

data Annotated :: forall a (b :: Type). Eql a (AnyQ :: Q b) -> Type
data Annotated (x :: Eql a (AnyQ :: Q b)) = Annotated

data Fields :: forall r (a :: Type). r (W :: Proxy a) -> Row Type -> Type
data Fields p q = Fields (Fields p q) (Record q)
