mod device_list;
mod file_picker;

pub(super) use device_list::DeviceList;
pub(super) use device_list::DeviceListCommand;

pub(super) use file_picker::FilePicker;
pub(super) use file_picker::FilePickerCommand;

pub(super) enum Screen {
    None,
    DeviceList(DeviceList),
    FilePicker(FilePicker),
}
