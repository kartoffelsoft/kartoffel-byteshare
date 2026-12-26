mod device_list;

pub(super) use device_list::DeviceList;
pub(super) use device_list::DeviceListCommand;

pub(super) enum Screen {
    None,
    DeviceList(DeviceList),
}
