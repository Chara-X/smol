use super::*;
use crate::future;
/// [smol::stream::block_on]
pub fn block_on<S>(stream: S) -> BlockOn<S>
where
    S: Stream + Unpin,
{
    BlockOn(stream)
}
/// [smol::stream::BlockOn]
pub struct BlockOn<S>(S);
impl<S> Iterator for BlockOn<S>
where
    S: Stream + Unpin,
{
    type Item = <S as Stream>::Item;
    fn next(&mut self) -> Option<Self::Item> {
        future::block_on(self.0.next())
    }
}
