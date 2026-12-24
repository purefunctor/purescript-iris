module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Witness :: forall k (a :: k). Proxy a
foreign import data Any :: forall k (a :: k) (b :: k). Proxy a
foreign import data Equal :: forall k. k -> k -> Type
foreign import data Tagged :: forall k. Type -> k -> Type
foreign import data AnyTagged :: forall k (p :: Type) (a :: k) (b :: Tagged p a). Tagged p a

data Applied :: Proxy (Proxy :: forall f. (forall (a :: Type). Proxy (f (Witness :: Proxy a)) -> Type) -> Type) -> Type
data Applied x = AppliedEnd | Applied (Applied x)

data Unscoped :: Proxy (Proxy :: (forall k (a :: k). Proxy (Any :: Proxy a) -> Type) -> Type) -> Type
data Unscoped x = UnscopedEnd | Unscoped (Unscoped x)

data Use x = Use (Unscoped x)

class Class :: Proxy (Proxy :: (forall k (a :: k). Proxy (Any :: Proxy a) -> Type) -> Type) -> Constraint
class Class x where
  member :: Class x => Int

data Escaping :: Proxy (Proxy :: forall x. (forall k (a :: k). Equal x a -> Type) -> Type) -> Type
data Escaping x = EscapingEnd | Escaping (Escaping x)

data InKind :: forall (p :: Type). Proxy (AnyTagged :: Tagged p Int) -> Proxy (Proxy :: forall (y :: (forall k (a :: k). Proxy (Any :: Proxy a) -> Type) -> Type). Proxy y -> Type) -> Type
data InKind x y = InKindEnd | InKind (InKind x y)

data LaterBinder :: ((forall f (a :: Type). Proxy (f (Witness :: Proxy a)) -> Type) -> Type) -> Type
data LaterBinder x = LaterBinderEnd | LaterBinder (LaterBinder x)

foreign import data Absurd :: forall (t :: Type). t

type KindOf :: forall k. k -> Type
type KindOf (a :: k) = k

type Twice r = r -> r

data Repeated :: KindOf (Absurd :: forall f. Twice (forall (a :: Type). Proxy (f (Witness :: Proxy a)) -> Type))
data Repeated x y = RepeatedEnd | Repeated (Repeated x y)

data Kept :: KindOf (Absurd :: forall (h :: Type). KindOf (Absurd :: forall g. Proxy g -> forall (b :: h). Proxy (g (Witness :: Proxy b)) -> Type))
data Kept x y = KeptEnd | Kept (Kept x y)

data Same :: forall k. k -> k -> Type
data Same a b = Same

data WrittenLater :: forall a. Proxy a -> forall b. Same a (Witness :: Proxy b) -> Type
data WrittenLater (x :: Proxy a) y = WrittenLaterEnd | WrittenLater (Same x (Witness :: Proxy a)) (WrittenLater Witness y)

data InferredLater :: KindOf (Absurd :: forall g. Proxy g -> forall (b :: Type). Proxy (g (Witness :: Proxy b)) -> Type)
data InferredLater x y = InferredLaterEnd | InferredLater (Same x Witness) (InferredLater Witness y)

data WrittenNested :: forall f. ((forall (a :: Type). Proxy (f (Witness :: Proxy a)) -> Type) -> Type) -> Type
data WrittenNested x = WrittenNestedEnd | WrittenNested (WrittenNested x)
