pub(crate) trait AtomicWidget<T> {
    fn get_widget(&self) -> &T;
}
