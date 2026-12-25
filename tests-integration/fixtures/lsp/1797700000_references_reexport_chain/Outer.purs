module Outer (module Exports) where

import Middle (chained, Shape(..), class Sized, size, (+++)) as Exports
