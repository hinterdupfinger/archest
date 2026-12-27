// Unrelated UI test that does not import @archest/* — must remain untouched!
export function checkDomElement(wrapper: {
  hasClass: (cls: string) => boolean;
}) {
  return wrapper.hasClass('is-active');
}
