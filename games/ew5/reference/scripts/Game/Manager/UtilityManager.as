package Game.Manager
{
   import Game.Manager.Utility.*;
   
   public class UtilityManager
   {
      
      private var mGF:* = null;
      
      public function UtilityManager(param1:*)
      {
         super();
         this.mGF = param1;
      }
      
      public function messagePop(param1:String = "", param2:int = 100) : Object
      {
         var _loc3_:* = new msg_pop_mc();
         _loc3_.initialise(this.mGF,param1,param2);
         return _loc3_;
      }
      
      public function infoTip(param1:*, param2:int = 10, param3:String = "", param4:String = "", param5:String = "", param6:int = 0, param7:int = 700, param8:int = 0, param9:int = 470) : *
      {
         var _loc10_:* = new info_tip_mc();
         _loc10_.init(this.mGF,param1,param2,param3,param4,param5,param6,param7,param8,param9);
         return _loc10_;
      }
      
      public function confirmDialogYesNo(param1:String = "", param2:String = "", param3:int = 350, param4:int = 250) : Object
      {
         return new ConfirmDialogYesNo(this.mGF,param1,param2,param3,param4);
      }
      
      public function confirmDialogOk(param1:String = "", param2:String = "", param3:int = 350, param4:int = 250) : Object
      {
         return new ConfirmDialogOk(this.mGF,param1,param2,param3,param4);
      }
      
      public function formatTime(param1:Number, param2:uint = 2) : String
      {
         var _loc3_:uint = 2;
         var _loc4_:uint = 1;
         var _loc5_:uint = 0;
         var _loc6_:uint = Math.floor(param1);
         var _loc7_:uint = Math.floor(_loc6_ / 3600);
         var _loc8_:uint = (_loc6_ - _loc7_ * 3600) / 60;
         var _loc9_:uint = _loc6_ - _loc7_ * 3600 - _loc8_ * 60;
         var _loc10_:String = param2 == _loc3_ ? _loc7_ + ":" : "";
         var _loc11_:String = param2 >= _loc4_ ? (param2 == _loc3_ && _loc8_ < 10 ? "0" : "") + _loc8_ + ":" : "";
         var _loc12_:String = (_loc9_ < 10 && param2 >= _loc4_ ? "0" : "") + _loc9_;
         return _loc10_ + _loc11_ + _loc12_;
      }
   }
}

