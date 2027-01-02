-- @inline export shownAlways always
-- @inline export joinedAlways always
-- @inline export emptyAlways always
module Library where

import Prelude

import Data.Newtype (class Newtype, unwrap, wrap)

step :: forall m a b. Bind m => m a -> (a -> m b) -> m b
step action next = action >>= next

ignore :: forall f a. Functor f => f a -> f Unit
ignore action = void action

same :: forall a. Eq a => a -> a -> Boolean
same = eq

describe :: forall a. Show a => a -> String
describe value = show value

order :: forall a. Ord a => a -> a -> Ordering
order left right = compare left right

compared :: forall a. Ord a => a -> a -> Ordering
compared = compare

shown :: forall a. Show a => a -> String
shown = show

joined :: forall a. Semigroup a => a -> a -> a
joined = append

shownEta :: forall a. Show a => a -> String
shownEta value = show value

unEta :: forall t a. Newtype t a => t -> a
unEta t = unwrap t

round :: forall t a. Newtype t a => t -> t
round t = wrap (unwrap t)

class Marker a

class Marker a <= Tagged a where
  tag :: a -> String

marked :: forall a. Marker a => a -> a
marked x = x

useless :: forall a. Tagged a => a -> a
useless x = marked x

shownAlways :: forall a. Show a => a -> String
shownAlways = show

joinedAlways :: forall a. Semigroup a => a -> a -> a
joinedAlways = append

emptyAlways :: forall a. Monoid a => a
emptyAlways = mempty
